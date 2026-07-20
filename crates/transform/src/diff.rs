use std::path::Path;
use std::fs;

use cog_core::error::CogError;

pub fn apply_rewrite_to_file(search: &str, template: &str, file_path: &str, dry_run: bool) -> Result<(), CogError> {
    let rule = super::rewrite::RewriteRule::new(search, template)?;
    let source = fs::read_to_string(file_path)
        .map_err(|e| CogError::Io(e, Some(Path::new(file_path).to_path_buf())))?;

    let result = rule.apply(&source, file_path)?;

    if result.matches_found == 0 {
        println!("  no matches in {file_path}");
        return Ok(());
    }

    println!("  {file_path}: {} match(es)", result.matches_found);

    if dry_run {
        println!("{}", super::rewrite::format_diff(&result));
    } else {
        fs::write(file_path, &result.rewritten)
            .map_err(|e| CogError::Io(e, Some(Path::new(file_path).to_path_buf())))?;
    }

    Ok(())
}
