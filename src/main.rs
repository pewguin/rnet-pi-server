use std::{fs::File, io::Write, time::Duration};

use openrnet::{command::rnet_id, socket};

use crate::{chair::Chair, error::ChairError};

mod chair;
mod error;

#[tokio::main]
async fn main() -> Result<(), ChairError> {
    let rsock = openrnet::socket::RnetSock::on_can0(0)?;
    let mut file = File::open("joystick.log").unwrap();

    writeln!(file, "x,y").unwrap();

    loop {
        let data = rsock.wait_for(rnet_id::JOYSTICK, socket::WAIT_ACCEPT_ANY_DEVICE, None).await?;
        if let Err(e) = writeln!(file, "{},{}", data[0], data[1]) {
            eprintln!("Error writing to file: {}", e);
        }
    }
}
