///!https://www.ymgal.games/developer

///!API endpoint: https://www.ymgal.games
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

// /oauth/token
// ?grant_type=client_credentials
// &client_id=YOUR_CLIENT_ID ymgal
// &client_secret=YOUR_CLIENT_SECRET luna0327
// &scope=public
#[derive(Debug, Serialize, Deserialize)]
pub struct AccessToken {
    pub access_token: Box<str>,
    pub token_type: Box<str>,
    pub expires_in: u64,
    pub scope: Box<str>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct TokenError {
    error: Box<str>,
    error_description: Box<str>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Response {
    pub success: bool,
    pub code: u16,
    pub msg: Option<Box<str>>,
    pub data: Option<Data>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Data {
    DataGame(DataGame),
    Person(Person),
    Organization(Organization),
    Character(Character),
}

// https://www.ymgal.games/developer#archive
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Archive {
    pub name: Box<str>,
    pub chinese_name: Option<Box<str>>,
    pub extension_name: Vec<ExtensionName>,
    pub introduction: Box<str>,
    pub state: Box<str>,
    // FREEZE
    // PROTECTED_PUBLISHED
    // PUBLIC_PUBLISHED
    pub weights: u32,
    pub main_img: Option<Box<str>>,
    pub more_entry: Vec<MoreEntry>,
    pub publish_version: u32,
    pub publish_time: Option<Box<str>>,
    pub publisher: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataGame {
    pub game: Game,
    pub cid_mapping: HashMap<Box<str>, CharacterMap>,
    pub pid_mapping: HashMap<Box<str>, PersonMap>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterMap {
    pub cid: u32,
    pub name: Box<str>,
    pub chinese_name: Option<Box<str>>,
    pub main_img: Box<str>,
    pub state: Box<str>,
    pub freeze: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonMap {
    pub pid: u32,
    pub name: Box<str>,
    pub chinese_name: Option<Box<str>>,
    pub main_img: Box<str>,
    pub state: Box<str>,
    pub freeze: bool,
}

// https://www.ymgal.games/developer#game
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    #[serde(flatten)]
    pub archive: Archive,
    pub gid: u64,
    pub developer_id: u64,
    pub have_chinese: bool,
    pub type_desc: Box<str>,
    pub release_date: Option<Box<str>>,
    pub restricted: bool,
    pub country: Option<Box<str>>,
    pub website: Vec<Website>,
    pub characters: Vec<CharacterRelation>,
    pub releases: Vec<Release>,
    pub staff: Vec<Staff>,
    #[serde(rename = "type")]
    pub _type: Box<str>,
    pub freeze: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterRelation {
    pub cid: u64,
    pub cv_id: Option<u64>,
    pub character_position: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub id: u64,
    pub release_name: Box<str>,
    pub related_link: Option<Box<str>>,
    pub platform: Box<str>,
    pub releasedate: Option<Box<str>>,
    pub release_language: Box<str>,
    pub restriction_level: Box<str>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Staff {
    pub sid: u64,
    pub pid: Option<u64>,
    pub job_name: Box<str>,
    pub emp_desc: Option<Box<str>>,
    pub emp_name: Box<str>,
}

// https://www.ymgal.games/developer#organization

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Organization {
    #[serde(flatten)]
    pub archive: Archive,
    pub org_id: u64,
    pub country: Option<Box<str>>,
    pub website: Vec<Website>,
    pub birthday: Option<Box<str>>,
}

// https://www.ymgal.games/developer#character
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Character {
    #[serde(flatten)]
    pub archive: Archive,
    pub cid: u64,
    pub gender: u8,
    pub birthday: Box<str>,
}

// https://www.ymgal.games/developer#person
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    #[serde(flatten)]
    pub archive: Archive,
    pub pid: u64,
    pub country: Box<str>,
    pub gender: u8,
    pub birthday: Box<str>,
    pub website: Box<[Website]>,
}

// https://www.ymgal.games/developer#内容字段建模
#[derive(Debug, Serialize, Deserialize)]
pub struct ExtensionName {
    pub name: Box<str>,
    #[serde(rename = "type")]
    pub _type: Option<Box<str>>,
    pub desc: Option<Box<str>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MoreEntry {
    key: Box<str>,
    value: Box<str>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Website {
    pub title: Box<str>,
    pub link: Box<str>,
}

// https://www.ymgal.games/developer#搜索游戏-精确
// /open/archive/search-game

// https://www.ymgal.games/developer#查询游戏详情
// /open/archive
