use std::env;

use xtask::CommandLine;

fn main() -> xtask::Result<()> {
    match CommandLine::parse(env::args().skip(1))? {
        CommandLine::Build(options) => xtask::build(options),
    }
}
