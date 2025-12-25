use clap::Args;
use tracing::info;

///
/// 不同进制的数字转换操作
///

#[derive(Debug, Args)]
#[command(version, about, long_about = None)]
pub struct ConversionArgs {
    source: Option<i64>,
}

impl ConversionArgs {
    pub fn execute(&self) {
        if let Some(num) = self.source.as_ref() {
            info!(
                "{:b} {:o} {:x} {:X} {:#x} {:#X}",
                num, num, num, num, num, num
            );
            return;
        }
    }
}
