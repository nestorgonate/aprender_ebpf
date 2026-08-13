mod adapter;
mod core;
mod utils;

use anyhow::Context as _;
use aya::programs::{Xdp, XdpMode};
use clap::Parser;
#[rustfmt::skip]
use log::{debug, warn};
use tokio::signal;
use dotenv::dotenv;
use std::env;
use std::net::Ipv4Addr;
use std::sync::Arc;
use chrono::Utc;
use log::error;
use crate::core::infra::postgresql::PostgresConnectionManager;
use crate::adapter::repository::firewall::FirewallRepo;
use crate::core::domain::entity::firewall::ControlIP;
use crate::core::port::repository::FirewallRepository;

#[derive(Debug, Parser)]
struct Opt {
    #[clap(short, long, default_value = "enp46s0")]
    iface: String,
    #[clap(short, long)]
    pub allow: Option<Ipv4Addr>,
    #[clap(short, long)]
    pub deny: Option<Ipv4Addr>
}

struct AppState{
    firewall_repo: FirewallRepo,
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let opt = Opt::parse();
    let Opt { iface, .. } = opt;
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let postgresql = PostgresConnectionManager::new(database_url);
    let db_conn = postgresql.new_postrgresql().await?;
    postgresql.migrate(&db_conn).await.unwrap_or_else(|err|{
        error!("{}", err);
    });
    let shared_state = Arc::new(AppState{
        firewall_repo: FirewallRepo::new(db_conn)
    });
    if let Some(allow_ip) = opt.allow{
        let control_ip = ControlIP::new(
            allow_ip.to_string(),
            true,
            Utc::now().naive_utc()
        );
        shared_state.firewall_repo.add_ip_address(control_ip).await.unwrap_or_else(|err|{
            error!("{}", err);
        });
    }
    if let Some(deny_ip) = opt.deny{
        let control_ip = ControlIP::new(
            deny_ip.to_string(),
            false,
            Utc::now().naive_utc()
        );
        shared_state.firewall_repo.add_ip_address(control_ip).await.unwrap_or_else(|err|{
            error!("{}", err);
        })
    }
    env_logger::init();

    // Bump the memlock rlimit. This is needed for older kernels that don't use the
    // new memcg based accounting, see https://lwn.net/Articles/837122/
    let rlim = libc::rlimit {
        rlim_cur: libc::RLIM_INFINITY,
        rlim_max: libc::RLIM_INFINITY,
    };
    let ret = unsafe { libc::setrlimit(libc::RLIMIT_MEMLOCK, &rlim) };
    if ret != 0 {
        debug!("remove limit on locked memory failed, ret is: {ret}");
    }

    // This will include your eBPF object file as raw bytes at compile-time and load it at
    // runtime. This approach is recommended for most real-world use cases. If you would
    // like to specify the eBPF program at runtime rather than at compile-time, you can
    // reach for `Bpf::load_file` instead.
    let mut ebpf = aya::Ebpf::load(aya::include_bytes_aligned!(concat!(
        env!("OUT_DIR"),
        "/firewall"
    )))?;
    match aya_log::EbpfLogger::init(&mut ebpf) {
        Err(e) => {
            // This can happen if you remove all log statements from your eBPF program.
            warn!("failed to initialize eBPF logger: {e}");
        }
        Ok(logger) => {
            let mut logger =
                tokio::io::unix::AsyncFd::with_interest(logger, tokio::io::Interest::READABLE)?;
            tokio::task::spawn(async move {
                loop {
                    let mut guard = logger.readable_mut().await.unwrap();
                    guard.get_inner_mut().flush();
                    guard.clear_ready();
                }
            });
        }
    }
    let program: &mut Xdp = ebpf.program_mut("firewall").unwrap().try_into()?;
    program.load()?;
    program.attach(&iface, XdpMode::default())
        .context("failed to attach the XDP program with default mode - try changing XdpMode::default() to XdpMode::Skb")?;

    let ctrl_c = signal::ctrl_c();
    println!("Waiting for Ctrl-C...");
    ctrl_c.await?;
    println!("Exiting...");

    Ok(())
}
