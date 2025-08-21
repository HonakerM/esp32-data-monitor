use anyhow::Result;
use esp_idf_svc::http::server::Configuration as HttpServerConfig;
use esp_idf_svc::http::server::{EspHttpServer, Method};

pub fn run_http_server<'a>() -> Result<EspHttpServer<'a>> {
    let mut config = &mut HttpServerConfig::default();
    config.http_port = 8080;

    let mut server = EspHttpServer::new(config)?;

    server.fn_handler("/", Method::Get, |request| -> Result<(), anyhow::Error> {
        let html = index_html();
        let mut response = request.into_ok_response()?;
        response.write(html.as_bytes())?;
        Ok(())
    })?;
    Ok(server)
}

fn templated(content: impl AsRef<str>) -> String {
    format!(
        r#"
<!DOCTYPE html>
<html>
    <head>
        <meta charset="utf-8">
        <title>esp-rs web server</title>
    </head>
    <body>
        {}
    </body>
</html>
"#,
        content.as_ref()
    )
}

fn index_html() -> String {
    templated("Hello from mcu!")
}
