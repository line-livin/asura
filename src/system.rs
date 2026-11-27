use serd::{Debug, Serilize};
use clap::{Args,Parse, Subcommand};


#[Derive(Debug, Serilize)]
pub struct system{
    #[clap(Subcommand)]
    system : string,
}


#[Derive (Debug, Serilize)]
pub enum system_status {
       
}


pub struct system_info {
    pub system_ram : u8,
    pub system_rom : u8,
    pub system_ip : From::string::new(),
    pub system_mack_id : From::string::new(),
}