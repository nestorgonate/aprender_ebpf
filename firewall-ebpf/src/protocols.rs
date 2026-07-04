//u8 representa 8 bits
//u16 respresenta 16 bits
//u32 respresenta 32 bits
//u64 respresenta 64 bits
//De bits a bytes divides por 8
//De bytes a bits multiplicas por 8

//14 bytes
#[repr(C)]
pub struct EthernetIIFrame{
    //[tipo de dato; cantidad] indica multiplicar 6 bytes por el valor de u8 que es 8 bits
    //6 bytes * 8 bits = 48 bits
    pub destionation_macaddress: [u8; 6],
    pub source_macaddress: [u8; 6],
    //Identifica si el tipo es IPv4, IPv6 u otro tipo de red
    pub ethernet_type: u16
}

#[repr(C)]
pub struct InternetProtocol{
    //Almacena la version y el tipo de servicio o ihl en 4 bits para cada uno
    //La version indica el formato del header. El ihl es el len del hader en 32 bits, valor minimo 5
    pub version_ihl: u8,
    //Indica parametros para manejar la diferente importancia de los paquetes en la red
    pub type_of_service: u8,
    //Len del datagrama en octetos. El len maximo es de 65535 octetos
    //Debido a que un len de 65535 octetos es impractico, cada host debe aceptar maximo 576 octetos
    pub total_len: u16,
    //Asignado por el sender para armar el fragmentos del paquete
    pub identification: u16,
    //Indica a que porcion del paquete pertenece el fragmento
    pub flags_and_fragment_offset: u16,
    //Indica cuanto tiempo el paquete se mantiene en sistema de internet
    //0 indica que debe ser destruido. Medida en segundos, decrece al ser procesado por un modulo
    pub ttl: u8,
    //Indica el protocolo en la siguiente capa de red
    pub protocol: u8,
    //Calculado y verificado en cada procesamiento del paquete
    pub header_checksum: u16,
    //IP del sender del paquete
    pub source_address: u32,
    //IP del destination del paquete
    pub destination_address: u32,
}