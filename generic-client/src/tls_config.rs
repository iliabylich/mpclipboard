use externally_driven_async_rt::tls::RealtimeClock;
use rustls::{ClientConfig, RootCertStore, pki_types::CertificateDer};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use rustls_native_certs::CertificateResult;
use std::sync::Arc;

pub(crate) fn tls_config(
    roots: impl IntoIterator<Item = impl AsRef<[u8]>>,
) -> Result<Arc<ClientConfig>, TlsConfigError> {
    let roots = root_cert_store(roots)?;
    #[cfg(debug_assertions)]
    let roots = with_dev_root_cert(roots);

    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let mut config = ClientConfig::builder_with_details(provider, Arc::new(RealtimeClock))
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];

    Ok(Arc::new(config))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn native_roots() -> Vec<CertificateDer<'static>> {
    let CertificateResult { certs, errors, .. } = rustls_native_certs::load_native_certs();
    for err in errors {
        log::warn!("failed to load root certificates: {err}");
    }
    certs
}

fn root_cert_store(
    roots: impl IntoIterator<Item = impl AsRef<[u8]>>,
) -> Result<RootCertStore, TlsConfigError> {
    let mut store = RootCertStore::empty();
    for root in roots {
        if let Err(err) = store.add(CertificateDer::from(root.as_ref())) {
            log::warn!("skipping root certificate: {err}");
        }
    }
    if store.is_empty() {
        return Err(TlsConfigError::NoRoots);
    }
    log::info!("loaded {} root certificates", store.len());
    Ok(store)
}

#[cfg(debug_assertions)]
fn with_dev_root_cert(mut roots: RootCertStore) -> RootCertStore {
    use rustls::pki_types::pem::PemObject;

    const PEM: &[u8] = include_bytes!("../../dev-certs/cert.pem");

    let cert = CertificateDer::from_pem_slice(PEM)
        .unwrap_or_else(|err| unreachable!("dev certificate is malformed: {err}"));
    roots
        .add(cert)
        .unwrap_or_else(|err| unreachable!("dev certificate is rejected: {err}"));
    roots
}

#[derive(Debug, thiserror::Error)]
pub enum TlsConfigError {
    #[error("no usable root certificates")]
    NoRoots,
    #[error("TLS error: {0}")]
    Rustls(#[from] rustls::Error),
}
