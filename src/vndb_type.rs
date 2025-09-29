//!https://api.vndb.org/kana

//!API endpoint: https://api.vndb.org/kana
use serde::{Deserialize, Serialize};

// /schema

// /stats
#[derive(Debug, Serialize, Deserialize)]
pub struct Stats {
    pub chars: u32,
    pub producers: u32,
    pub releases: u32,
    pub staff: u32,
    pub tags: u16,
    pub traits: u16,
    pub vn: u32,
}

// /user

// /authinfo
#[derive(Debug, Serialize, Deserialize)]
pub struct AuthInfo {
    id: Box<str>,
    permissions: Box<[Box<str>]>,
    username: Box<str>,
}

// /vn POST
#[derive(Debug, Serialize, Deserialize)]
pub struct Vndb {}
