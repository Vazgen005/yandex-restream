use actix_web::http::header::HeaderMap as ActixHeaderMap;
use actix_web::web::Bytes;
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, get, web};
use reqwest::header::{HeaderMap as ReqwestHeaderMap, HeaderName, HeaderValue};
use serde::Deserialize;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;

const YANDEX_API_URL: &str = "https://cloud-api.yandex.net/v1/disk/public/resources/download?public_key=https://disk.yandex.ru/";

#[derive(Deserialize)]
struct YandexAnswer {
    href: String,
}

async fn fetch_download_url(dl_path: String) -> Result<String, String> {
    let api_url = format!("{YANDEX_API_URL}{dl_path}");
    let resp = reqwest::get(api_url)
        .await
        .and_then(|resp| resp.error_for_status())
        .map_err(|err| format!("{err:#?}"))?
        .json::<YandexAnswer>()
        .await
        .map_err(|err| format!("{err:#?}"))?;
    Ok(resp.href)
}

fn convert_actix_to_reqwest(actix_headers: &ActixHeaderMap) -> ReqwestHeaderMap {
    let mut reqwest_headers = ReqwestHeaderMap::new();
    for (name, value) in actix_headers.iter() {
        // Convert via string representation (safe for valid HTTP headers)
        let name_str = name.as_str();
        let value_bytes = value.as_bytes();

        // These can only fail on invalid header names/values — unlikely in real HTTP
        if let (Ok(name), Ok(value)) = (
            HeaderName::from_bytes(name_str.as_bytes()),
            HeaderValue::from_bytes(value_bytes),
        ) {
            reqwest_headers.insert(name, value);
        }
        // Optionally log skipped headers
    }
    reqwest_headers
}

#[get("/{dl_type}/{yandex_dl_id}")]
async fn main_endpoint(req: HttpRequest, path: web::Path<(String, String)>) -> impl Responder {
    let (dl_type, yandex_dl_id) = path.into_inner();
    let dl_path = format!("{}/{}", dl_type, yandex_dl_id);

    let mut headers = req.headers().clone();
    let _ = headers.remove("Host");
    let _ = headers.remove("host");
    let _ = headers.remove("Referer");
    let _ = headers.remove("referer");

    let url_res = fetch_download_url(dl_path).await;

    let Ok(url) = url_res else {
        return HttpResponse::BadGateway().body(url_res.unwrap_err());
    };

    let http_client = reqwest::Client::builder().build().unwrap();

    let yandex_resp_res = http_client
        .get(url)
        .headers(convert_actix_to_reqwest(&headers))
        .send()
        .await
        .and_then(|resp| resp.error_for_status());

    let Ok(mut yandex_resp) = yandex_resp_res else {
        return HttpResponse::BadGateway().body(yandex_resp_res.unwrap_err().to_string());
    };
    let yandex_headers = yandex_resp.headers().clone();

    let (tx, rx) = mpsc::channel::<Result<Bytes, String>>(10);

    tokio::spawn(async move {
        while let Some(chunk) = yandex_resp.chunk().await.unwrap() {
            let _ = tx.send(Ok(chunk)).await;
        }
    });

    let tokio_stream = ReceiverStream::new(rx);

    let mut resp = HttpResponse::Ok();
    for (name, value) in yandex_headers.iter() {
        resp.append_header((name.as_str(), value.as_bytes()));
    }
    resp.streaming(tokio_stream)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    let port_res = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>();

    let Ok(port) = port_res else {
        return Err(std::io::Error::other(
            "Invalid port in PORT environment variable",
        ));
    };

    HttpServer::new(|| App::new().service(main_endpoint))
        .bind(("0.0.0.0", port))?
        .run()
        .await
}
