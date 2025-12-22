use clap::Parser;

use crate::args::command::Cli;

///
/// 所有的参数都放置在这里进行读取
///
pub mod command;

pub fn execute() {
    let args = Cli::parse();
    args.run();
}
