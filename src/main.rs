extern crate clap;
// extern crate serde;
// extern crate serde_derive;
// extern crate serde_json;
extern crate ini;
extern crate core;

mod enso;

use std::error::Error as StdError;
use clap::{App, Arg};
use colored::Colorize;
use ini::Ini;

pub static DEFAULT_CONF: &str = "./.enso-cli.conf";
pub static BOT_ID: &str = "2010394946";
pub static AUTH_TOKEN: &str = "AAHecKtpCxZvIIZ-Sgyidoa8YhSPbrXtzUg";

#[tokio::main]
async fn main() -> Result<(), Box<dyn StdError>> {
    let app = App::new("enso-cli")
        .version("0.1")
        .author("Anton Sadovnikov <sadovnikoff@gmail.com>")
        .about("An Enso node client. Read http://sadovnikov.space/default/docs")
        .arg(Arg::with_name("config")
            .short('c')
            .long("config")
            .takes_value(true)
            .help("A config file path"))
        .arg(Arg::with_name("url")
            .short('u')
            .long("url")
            .takes_value(true)
            .help("Node API Url"))
        .arg(Arg::with_name("bot")
            .short('b')
            .long("bot")
            .takes_value(true)
            .help("A telegram bot ID to put in"))
        .arg(Arg::with_name("silent")
            .short('s')
            .takes_value(false)
            .help("Silent mode"))
        .arg(Arg::with_name("token")
            .short('t')
            .long("token")
            .takes_value(true)
            .help("Authentication token"));

    let _matches = app.get_matches();
    let _api_url = _matches.value_of("url").unwrap_or(enso::api::API_URL);
    let _bot_id = _matches.value_of("bot").unwrap_or(BOT_ID);
    let _auth_token = _matches.value_of("token").unwrap_or(AUTH_TOKEN);
    let _config_path = _matches.value_of("config").unwrap_or(DEFAULT_CONF);
    let _silent_mode: bool = _matches.is_present("silent");
    let _config: Option<Ini> = match Ini::load_from_file(_config_path) {
        Ok(_ini) => {
            Some(_ini)
        },
        Err(_e) => {
            let mut new_config = Ini::new();
            new_config.with_section(None::<String>)
                .set("silent", _silent_mode.to_string());
            new_config.with_section(Some("Service"))
                .set("apiUrl", _api_url);
            new_config.write_to_file(_config_path).unwrap();
            None
        },
    };

    if !(_silent_mode) {
        println!("{}: {}", format!("Config file").green(), _config_path);
        println!("{}: {}", format!("Node API Url").green(), _api_url);
        println!("{}: {}", format!("Bot ID").green(), _bot_id);
        println!("{}: {}\n---", format!("Auth token").green(), _auth_token);
    }

    let status = enso::api::get_status_async(Some(_api_url.to_string()));

    match status.await.await {
        Ok(r) => { println!("{}", r.text().await.unwrap()) },
        Err(e) => {
            eprintln!("{}: {}", format!("ERROR").bright_red(), e.to_string());
            //if let Some(io_e) = enso::error::find::<hyper::Error>(&e) {
//                panic!("{:?}", io_e.source().unwrap().source().unwrap());
//            }
            std::process::exit(111)
            //Err(e)?
        },
    };

    Ok(())
}