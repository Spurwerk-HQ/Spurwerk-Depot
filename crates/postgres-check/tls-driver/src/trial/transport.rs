// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A direct PostgreSQL handshake with a single test root and a role certificate.

use std::io;
use std::net::Ipv4Addr;
use std::path::Path;
use std::sync::Arc;

use rustls::client::Resumption;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use rustls::{CertificateError, ClientConfig, NamedGroup, ProtocolVersion, RootCertStore};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;

use super::{Login, Trial};

const HOST: &str = "db.test";
const POSTGRES_PORT: u16 = 5432;
const ALPN: &[u8] = b"postgresql";

#[derive(Clone, Copy)]
pub(super) enum Trust {
    Original,
    Replacement,
}

#[derive(Clone, Copy)]
pub(super) enum Refusal {
    WrongName,
    Expired,
    Issuer,
}

impl Refusal {
    fn matches(self, error: &io::Error) -> bool {
        let Some(rustls::Error::InvalidCertificate(reason)) = error
            .get_ref()
            .and_then(|source| source.downcast_ref::<rustls::Error>())
        else {
            return false;
        };
        match self {
            Self::WrongName => matches!(
                reason,
                CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. }
            ),
            Self::Expired => matches!(
                reason,
                CertificateError::Expired | CertificateError::ExpiredContext { .. }
            ),
            Self::Issuer => matches!(reason, CertificateError::UnknownIssuer),
        }
    }
}

impl Trust {
    fn connector(self, login: Login) -> Trial<TlsConnector> {
        let directory = Path::new("/var/lib/postgresql");
        let anchor = match self {
            Self::Original => "original-ca.crt",
            Self::Replacement => "replacement-ca.crt",
        };
        let mut roots = RootCertStore::empty();
        roots.add(CertificateDer::from_pem_file(directory.join(anchor))?)?;
        let role = login.role();
        let certificate = CertificateDer::from_pem_file(directory.join(format!("{role}.crt")))?;
        let key = PrivateKeyDer::from_pem_file(directory.join(format!("{role}.key")))?;
        #[expect(
            deprecated,
            reason = "The isolated database trial requires the approved classical ring provider."
        )]
        let provider = rustls::crypto::ring::default_provider();
        let mut config = ClientConfig::builder_with_provider(Arc::new(provider))
            .with_protocol_versions(&[&rustls::version::TLS13])?
            .with_root_certificates(roots)
            .with_client_auth_cert(vec![certificate], key)?;
        config.resumption = Resumption::disabled();
        config.enable_early_data = false;
        config.alpn_protocols = vec![ALPN.to_vec()];
        Ok(TlsConnector::from(Arc::new(config)))
    }

    pub(super) async fn connect(self, login: Login) -> Trial<TlsStream<TcpStream>> {
        let connector = self.connector(login)?;
        let socket = TcpStream::connect((Ipv4Addr::LOCALHOST, POSTGRES_PORT)).await?;
        let stream = connector
            .connect(ServerName::try_from(HOST)?, socket)
            .await?;
        let (_, session) = stream.get_ref();
        if session.protocol_version() != Some(ProtocolVersion::TLSv1_3)
            || session.alpn_protocol() != Some(ALPN)
            || session
                .negotiated_key_exchange_group()
                .map(rustls::crypto::SupportedKxGroup::name)
                != Some(NamedGroup::X25519)
        {
            return Err("unexpected PostgreSQL TLS negotiation".into());
        }
        Ok(stream)
    }

    pub(super) async fn require_refusal(self, refusal: Refusal) -> Trial {
        let host = match refusal {
            Refusal::WrongName => "wrong.test",
            Refusal::Expired | Refusal::Issuer => HOST,
        };
        let connector = self.connector(Login::Runtime)?;
        let socket = TcpStream::connect((Ipv4Addr::LOCALHOST, POSTGRES_PORT)).await?;
        match connector.connect(ServerName::try_from(host)?, socket).await {
            Err(error) if refusal.matches(&error) => Ok(()),
            Ok(_) | Err(_) => Err("expected a specific TLS certificate refusal".into()),
        }
    }
}
