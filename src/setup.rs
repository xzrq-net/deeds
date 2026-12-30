use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

/// `deeds init`: create the tracker at cwd. It writes nothing else: pointing
/// agents at `deeds skill` is up to the user's own agent config. Rerunnable;
/// refuses under an existing tracker.
pub fn init(root: &Path) -> Result<()> {
    for dir in root.ancestors().skip(1) {
        if dir.join(".deeds").is_dir() {
            bail!(
                "tracker already exists above: {}",
                dir.join(".deeds").display()
            );
        }
    }
    let deeds = root.join(".deeds");
    if !deeds.is_dir() {
        let closed = deeds.join("closed");
        fs::create_dir_all(&closed).with_context(|| format!("create {}", closed.display()))?;
        println!("initialized {}", deeds.display());
    }
    Ok(())
}

/// `deeds init` with `DEEDS_DIR` set: create that tracker, a git repo of its
/// own unless it sits inside one.
pub fn init_standalone(dir: &Path) -> Result<()> {
    if !dir.is_dir() {
        fs::create_dir_all(dir).with_context(|| format!("create {}", dir.display()))?;
        println!("initialized {}", dir.display());
    }
    crate::vcs::init_repo(dir)
}
