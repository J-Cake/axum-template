use clap::Parser;
use serde::Deserialize;
use serde::Serialize;
use std::convert::Infallible;
use std::io;
use std::net::SocketAddr;
use std::ops::Deref;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::OnceLock;
use tokio::net::TcpListener;
use tokio::net::UnixListener;
use tokio::sync::OnceCell;
use url::Url;

static ARGS: OnceLock<Args> = OnceLock::new();

#[derive(Debug, Serialize, Deserialize, clap::Parser)]
pub(crate) struct Args {
	#[clap(long = "bin", default_value = "/run/file-browser.sock", env = "BIND")]
	pub(crate) bind: Bind,

	#[clap(long = "discovery", default_value = "https://keycloak.jschneiderprojects.au/realms/master/.well-known/openid-configuration", env = "OAUTH_DISCOVERY")]
	pub(crate) discovery: Url,

	#[clap(long = "secret", default_value = "/run/secrets/oauth_secret.txt", env = "SECRET_PATH")]
	pub(crate) secret: PathBuf,

	#[serde(skip)]
	#[clap(skip)]
	resolution: Resolution
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) enum Bind {
	Socket(SocketAddr),
	Path(PathBuf),
}

impl FromStr for Bind {
	type Err = Infallible;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		Ok(match s.parse::<SocketAddr>() {
			Ok(addr) => Bind::Socket(addr),
			Err(_) => Bind::Path(PathBuf::from(s)),
		})
	}
}

impl Bind {
	pub(crate) async fn listen(self, app: axum::Router) -> io::Result<()> {
		match self {
			Bind::Path(path) => axum::serve(UnixListener::bind(path)?, app).await?,
			Bind::Socket(socket) => axum::serve(TcpListener::bind(socket).await?, app).await?
		};

		Ok(())
	}
}

impl Args {
	pub(crate) fn get<'a>() -> &'a Args {
		ARGS.get_or_init(Args::parse)
	}

	pub(crate) async fn secret(&self) -> impl Deref<Target=Vec<u8>> {
		self.resolution.secret
			.get_or_try_init(async || tokio::fs::read(&self.secret).await)
			.await
			.expect("Could not get secret")
	}

	pub(crate) async fn discovery(&self) -> impl Deref<Target=OidcResolution> {
		self.resolution.oidc.get_or_try_init(async || reqwest::get(self.discovery.as_str()).await?
			.json().await)
			.await
			.expect("Could not perform OIDC discovery")
	}

	pub(crate) async fn jwks(&self) -> impl Deref<Target=Jwks> {
		self.resolution.jwks.get_or_try_init(async || reqwest::get(self.discovery().await.jwks.as_str()).await?
			.json().await)
			.await
			.expect("Could not perform OIDC discovery")
	}
}

#[derive(Debug, Clone, Default)]
struct Resolution {
	secret: OnceCell<Vec<u8>>,
	oidc: OnceCell<OidcResolution>,
	jwks: OnceCell<Jwks>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct OidcResolution {
	pub(crate) issuer: String,

	#[serde(rename = "authorization_endpoint")]
	pub(crate) auth: Url,

	#[serde(rename = "token_endpoint")]
	pub(crate) token: Url,

	#[serde(rename = "jwks_uri")]
	jwks: Url
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Jwks {
	keys: Vec<()>
}