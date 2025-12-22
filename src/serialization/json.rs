use std::{fs, io::Error, path::PathBuf};

use clap::Args;
use serde_json::Value;
use tracing::{error, info};

///
/// 放置json序列化的解析,美化,以及转换成其他序列化格式的操作功能
/// 1. 目前提供如下的功能
/// 1. 提供json的美化
/// 2. 提供json的压缩
/// 3. 提供json转成yaml
///
#[derive(Debug, Args)]
#[command(version, about, long_about = None)]
pub struct JsonArgs {
    #[arg(short, long, help = "pretty print json")]
    pretty: Option<String>,

    #[arg(short, long, help = "compact print json")]
    compact: Option<String>,

    #[arg(long = "pf", help = " pretty print json file")]
    pretty_file: Option<PathBuf>,

    #[arg(long = "cf", help = " compact print json file")]
    compact_file: Option<PathBuf>,
}

impl JsonArgs {
    pub fn execute(&self) {
        if let Some(pretty) = self.pretty.as_ref() {
            match serde_json::from_str::<Value>(pretty) {
                Ok(json) => {
                    info!("{}", serde_json::to_string_pretty(&json).unwrap());
                    return;
                }
                Err(err) => {
                    error!("{}", err);
                }
            }
        }
        if let Some(compact) = self.compact.as_ref() {
            match serde_json::from_str::<Value>(compact) {
                Ok(json) => {
                    info!("{}", serde_json::to_string(&json).unwrap());
                    return;
                }
                Err(err) => {
                    error!("{}", err);
                }
            }
        }
        if let Some(file) = self.compact_file.as_ref() {
            match self.compact_file_json(file) {
                Ok(_) => {
                    return;
                }
                Err(err) => {
                    error!("{}", err);
                }
            }
        }
        if let Some(file) = self.pretty_file.as_ref() {
            match self.pretty_file_json(file) {
                Ok(_) => {
                    return;
                }
                Err(err) => {
                    error!("{}", err);
                }
            }
        }
    }

    pub fn pretty_file_json(&self, path: &PathBuf) -> Result<(), serde_json::Error> {
        fs::read_to_string(path)
            .map(|json| {
                serde_json::from_str::<Value>(&json).map(|val| {
                    info!("{}", serde_json::to_string_pretty(&val).unwrap());
                })
            })
            .unwrap()
    }

    pub fn compact_file_json(&self, path: &PathBuf) -> Result<(), serde_json::Error> {
        fs::read_to_string(path)
            .map(|json| {
                serde_json::from_str::<Value>(&json).map(|val| {
                    info!("{}", serde_json::to_string(&val).unwrap());
                })
            })
            .unwrap()
    }
}
