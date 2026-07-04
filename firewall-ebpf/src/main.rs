#![no_std]
#![no_main]

mod protocols;
use aya_ebpf::{bindings::xdp_action, macros::xdp, programs::XdpContext};
use aya_log_ebpf::info;
use core::mem;
use protocols::{EthernetIIFrame, InternetProtocol};
use aya_ebpf::macros::map;
use aya_ebpf::maps::HashMap;

const ALLOW_IP: u32 = 1;
const DENY_IP:u32 =0;

#[map(name = "CONTROL_IP")]
static CONTROL_IP: HashMap<u32, u32> = HashMap::with_max_entries(1024 ,0);

#[xdp]
pub fn firewall(ctx: XdpContext) -> u32 {
    match try_firewall(ctx) {
        Ok(ret) => ret,
        Err(_) => xdp_action::XDP_ABORTED,
    }
}

fn try_firewall(ctx: XdpContext) -> Result<u32, ()> {
    let ethernet_ptr: *const EthernetIIFrame = ptr_at(&ctx, 0)?;
    //Puntero externo de Rust, se debe usar unsafe para evitar problemas con el borrow checker
    let raw_ethernet_type = unsafe{(*ethernet_ptr).ethernet_type};
    let ethernet_type = u16::from_be(raw_ethernet_type);
    if ethernet_type == 0x800{
        let internet_protocol_ptr: *const InternetProtocol = ptr_at(&ctx, 14)?;
        let source_ip = process_ipv4(&ctx, internet_protocol_ptr)?;
        unsafe{
            if let Some(control) = CONTROL_IP.get(&source_ip){
                if *control == DENY_IP{
                    return Ok(xdp_action::XDP_ABORTED);
                }
            }
        }
    }else{
        info!(&ctx, "Procesando un paquete no IPv4")
    }
    Ok(xdp_action::XDP_PASS)
}

//Inline indica al compilador que reemplace cada llamada a la funcion por el codigo
//No se realizan saltos a la funcion para evitar almacenar redireccion y memoria en el stack
#[inline(always)]
fn ptr_at<T>(ctx: &XdpContext, offset: usize) -> Result<*const T, ()>{
    let ptr_start = ctx.data();
    let ptr_end = ctx.data_end();
    let len = mem::size_of::<T>();
    let new_ptr = ptr_start.checked_add(offset).ok_or(())?;
    if new_ptr + len > ptr_end {
        return Err(());
    }
    Ok(new_ptr as *const T)
}

#[inline(always)]
fn process_ipv4(c: &XdpContext, raw: *const InternetProtocol) -> Result<u32, ()>{
    let raw_ip = unsafe{(*raw).source_address};
    let raw_protocol = unsafe{(*raw).protocol};
    let source_ip = u32::from_be(raw_ip);
    info!(&c, "Paquete con IP: {} Protocol: {}", source_ip, raw_protocol);
    Ok(source_ip)
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[unsafe(link_section = "license")]
#[unsafe(no_mangle)]
static LICENSE: [u8; 13] = *b"Dual MIT/GPL\0";
