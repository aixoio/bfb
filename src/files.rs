use std::fs;

pub fn folders(path: &str) -> anyhow::Result<Vec<String>> {
    let folders = fs::read_dir(path)?
        .filter_map(|r| r.ok())
        .filter_map(|item| {
            let ftype = item.file_type().ok()?;

            if ftype.is_dir() {
                Some(item.file_name().into_string().ok()?)
            } else {
                None
            }
        })
        .collect();
    Ok(folders)
}

pub fn files(path: &str) -> anyhow::Result<Vec<String>> {
    let files = fs::read_dir(path)?
        .filter_map(|r| r.ok())
        .filter_map(|item| {
            let ftype = item.file_type().ok()?;

            if !ftype.is_dir() {
                Some(item.file_name().into_string().ok()?)
            } else {
                None
            }
        })
        .collect();
    Ok(files)
}
