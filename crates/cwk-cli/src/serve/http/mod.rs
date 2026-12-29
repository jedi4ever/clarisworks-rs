//! A minimal HTTP/1.1 server for `cwk serve` (ADR 0019): GET and HEAD only, one request per
//! connection, bounded request size, bounded worker threads, panics caught per request.

mod request;
mod response;
mod server;

#[cfg(test)]
pub use request::Method;
pub use request::Request;
pub use response::Response;
pub use server::{serve, Handler, ServerConfig};

#[cfg(test)]
mod request_test;
#[cfg(test)]
mod server_test;
