use std::{
    fs::File,
    io::{BufReader, Error, Read},
    path::PathBuf,
};

use base64::{Engine, prelude::BASE64_STANDARD};
use chrono::{FixedOffset, TimeZone};
use clap::{Args, Parser, Subcommand};
use tracing::{error, info};

use crate::{number::conversion::ConversionArgs, serialization::json::JsonArgs, serialization::proto::ProtoArgs};

///
/// 命令行的解析和定义
///

#[derive(Debug, Parser)]
#[command(name = "xtool")]
#[command(
    about = "Multi-tool for person",
    long_about = "A multi-tool for person"
)]
pub(crate) struct Cli {
    #[command(subcommand)]
    command: Commands,
}

impl Cli {
    pub(crate) fn run(&self) {
        match &self.command {
            Commands::Base64(args) => {
                args.execute();
            }
            Commands::Time(time) => {
                time.execute();
            }
            Commands::Json(json) => {
                json.execute();
            }
            Commands::Number(number) => {
                number.execute();
            }
            Commands::Proto(proto) => {
                proto.execute();
            }
        }
    }
}

#[derive(Debug, Subcommand)]
enum Commands {
    #[command(
        arg_required_else_help = true,
        about = "Base64 encode/decode",
        long_about = "Base64 input string or file path encode or decode"
    )]
    Base64(Base64Args),

    #[command(about = "Time tool", long_about = "Time series command")]
    Time(TimeArgs),

    #[command(
        arg_required_else_help = true,
        about = "Json tool",
        long_about = "Json command"
    )]
    Json(JsonArgs),

    #[command(about = "Number tool", long_about = "Number command")]
    Number(ConversionArgs),

    #[command(
        arg_required_else_help = true,
        about = "Proto tool",
        long_about = "Proto binary parser command"
    )]
    Proto(ProtoArgs),
}

///
/// 处理Base64的功能的命令行
#[derive(Debug, Args)]
#[command(version, about, long_about = None)]
struct Base64Args {
    ///
    /// 这个地方执行的时候完成的命令是
    /// xtool base64 -d eHRvb2wK 然后这个decode承接的内容就是: eHRvb2wK
    #[arg(short = 'd', long = "decode", help = "decode content")]
    decode: Option<String>,

    ///
    /// 文件地址
    file: Option<PathBuf>,

    #[arg(short = 'e', long = "encode", help = "encode content")]
    encode: Option<String>,
}

impl Base64Args {
    fn execute(&self) {
        if let Some(source) = self.source() {
            if let Err(err) = self.encode_file(source) {
                error!("file:{:?} error:{}", source, err);
            }
            return;
        }
        if let Some(content) = self.encode() {
            info!("{}", self.encode_content(content));
            return;
        }
        if let Some(content) = self.decode() {
            match BASE64_STANDARD.decode(content) {
                Ok(decoded) => info!("{}", String::from_utf8_lossy(&decoded)),
                Err(err) => error!("source:{} error:{}", content, err),
            }
            return;
        }
    }

    fn source(&self) -> &Option<PathBuf> {
        &self.file
    }

    fn encode(&self) -> &Option<String> {
        &self.encode
    }

    fn decode(&self) -> &Option<String> {
        &self.decode
    }

    fn encode_content(&self, source: &str) -> String {
        let mut result = String::new();
        BASE64_STANDARD.encode_string(source, &mut result);
        return result;
    }

    fn encode_u8(&self, source: &[u8]) -> String {
        let mut result = String::new();
        BASE64_STANDARD.encode_string(source, &mut result);
        return result;
    }

    fn encode_file(&self, file: &PathBuf) -> Result<(), Error> {
        let file = File::open(file)?;
        let mut reader = BufReader::new(file);
        let length: usize = 1024 * 12;
        let mut buffer = vec![0; length];
        loop {
            let count = reader.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            let encode = self.encode_u8(&buffer[..count]);
            info!("{}", encode);
        }

        Ok(())
    }
}

///
/// 处理Time系列的命令行
#[derive(Debug, Args)]
#[command(version, about, long_about = "Time series command")]
struct TimeArgs {
    #[arg(short = 's', long = "second", help = "seconds to timestamp")]
    second: Option<i64>,

    #[arg(short = 'm', long = "millis", help = "milliseconds to timestamp")]
    millis: Option<i64>,

    #[arg(long = "ts", help = "timestamp to seconds")]
    timestamp_second: Option<String>,

    #[arg(long = "tm", help = "timestamp to milliseconds")]
    timestamp_millis: Option<String>,
}

impl TimeArgs {
    pub fn execute(&self) {
        if let Some(second) = self.second {
            let time = chrono::Local.timestamp_opt(second, 0);
            info!("{}", time.unwrap());
            return;
        }
        if let Some(millis) = self.millis {
            let time = chrono::Local.timestamp_millis_opt(millis);
            info!("{}", time.unwrap());
            return;
        }
        if let Some(timestamp_second) = self.timestamp_second.as_ref() {
            match self.parse_time(timestamp_second) {
                Ok(time) => {
                    info!("{}", time / 1000);
                    return;
                }
                Err(e) => {
                    error!("{}", e);
                    return;
                }
            }
        }
        if let Some(timestamp_millis) = self.timestamp_millis.as_ref() {
            match self.parse_time(timestamp_millis) {
                Ok(time) => {
                    info!("{}", time);
                    return;
                }
                Err(e) => {
                    error!("{}", e);
                    return;
                }
            }
        }
        let time = chrono::Local::now();
        let millis = time.timestamp_millis();
        info!("{} {} {}", time, millis / 1000, millis);
    }

    pub fn parse_time(&self, time: &str) -> Result<i64, chrono::ParseError> {
        let time = chrono::NaiveDateTime::parse_from_str(time, "%Y-%m-%d %H:%M:%S")?;
        let hour = 3600;
        let tz = FixedOffset::east_opt(8 * hour).expect("set time zone is error!");
        let result = time.and_local_timezone(tz).unwrap();
        return Ok(result.timestamp_millis());
    }
}

#[cfg(test)]
mod tests {

    use chrono::{FixedOffset, NaiveDateTime};
    use tracing::info;

    fn init() {
        tracing_subscriber::fmt().init();
    }

    #[test]
    fn test_chrono_parse_timestamp() {
        init();
        let time =
            NaiveDateTime::parse_from_str("2025-12-19 15:12:14", "%Y-%m-%d %H:%M:%S").unwrap();

        let hour = 3600;
        let tz = FixedOffset::east_opt(8 * hour).unwrap();

        let result = time.and_local_timezone(tz).unwrap();
        info!("查看毫秒数:{}", result.timestamp_millis());
    }
}
