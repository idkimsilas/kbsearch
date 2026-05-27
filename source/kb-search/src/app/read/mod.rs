use std::io::BufRead;

use anyhow::Context;

use crate::app::agentic;

pub fn read_file(
    bundle_name: &str,
    file_name: &str,
    offset: Option<usize>,
    limit: Option<usize>,
) -> anyhow::Result<()> {
    let error_header = format!("Read file '{}' from bundle '{}'", file_name, bundle_name);

    let bundle_path = format!("{}/{}/data/", crate::app::get_kb_folder_path(), bundle_name);

    if !std::path::Path::new(&bundle_path).exists() {
        agentic::display_tool_error(&error_header, agentic::BUNDLE_DOESNT_EXIST_ERROR);
        return Ok(());
    }

    let file_path = format!("{}{}", bundle_path, file_name);

    if !std::path::Path::new(&file_path).exists() {
        agentic::display_tool_error(
            &error_header,
            "The specified file doesn't exist, please use 'kb-search glob' to see the list of available files",
        );

        return Ok(());
    }

    if let Some(v) = offset
        && v == 0
    {
        agentic::display_tool_error(&error_header, "Offset must be greater than 0 if set");
        return Ok(());
    }

    if let Some(v) = limit
        && v == 0
    {
        agentic::display_tool_error(&error_header, "Limit must be greater than 0 if set");
        return Ok(());
    }

    let offset = offset.unwrap_or(1);
    let limit = limit.unwrap_or(usize::MAX);
    let offset_limit = offset.saturating_add(limit);

    let file = std::fs::OpenOptions::new()
        .read(true)
        .open(&file_path)
        .with_context(|| format!("failed to open file '{}'", file_path))?;

    if file.metadata()?.len() == 0 {
        agentic::display_tool_error(&error_header, "The specified file is empty");
        return Ok(());
    }

    let mut line_number = 0;
    let mut result = String::new();
    let reader = std::io::BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        line_number += 1;

        if line_number >= offset && line_number < offset_limit {
            // claude code does read with this symbol, this exact way. So, i'm doing it
            // too as maybe it was trained on this symbol
            result.push_str(format!("{line_number}→{}\n", line).as_str());
        }

        if limit > 0 && line_number >= offset_limit {
            break;
        }
    }

    agentic::display_text(result)?;

    Ok(())
}
