// pub mod error;

pub mod api {
    extern crate reqwest;

    use std::future::Future;
    use reqwest::{Error, Response};

    pub static API_URL: &str = "http://enso.localhost";

    // pub fn get_status() -> Result<String, reqwest::Error> {
    //     let resp = reqwest::blocking::get(self::API_URL).unwrap().text();
    //     resp
    // }

    pub async fn get_status_async(url: Option<String>) -> impl Future<Output = Result<Response, Error>> {
        let _url = url.clone().unwrap_or(url.unwrap_or(self::API_URL.to_string()));
        let client = reqwest::Client::new();
        let request_builder = client.get(_url);

        return request_builder.send();
    }

}