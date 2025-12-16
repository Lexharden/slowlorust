use std::sync::Arc;
use rustls::{ClientConfig, RootCertStore};
use tokio_rustls::TlsConnector;

pub fn create_tls_connector() -> TlsConnector {
    let mut root_store = RootCertStore::empty();

    // Cargar certificados del sistema
    for cert in rustls_native_certs::load_native_certs().expect("could not load platform certs") {
        root_store.add(cert).ok();
    }

    let config = ClientConfig::builder()
        .with_root_certificates(root_store)
        .with_no_client_auth();

    TlsConnector::from(Arc::new(config))
}