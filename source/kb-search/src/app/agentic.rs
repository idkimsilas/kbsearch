use markdown_builder::Markdown;

use crate::{app, constants};

// common error
pub const BUNDLE_DOESNT_EXIST_ERROR: &str = "The specified bundle doesn't exist, please use 'kb-search list' to see the list of available bundles";

fn display_output(md: impl ToString, extension: &str) -> anyhow::Result<()> {
    let md = md.to_string();

    if md.len() >= constants::MAXIMUM_OUTPUT_SIZE {
        let id = memorable_ids::generate(memorable_ids::GenerateOptions {
            components: 5,
            suffix: None,
            separator: "-".to_owned(),
        })?;

        let output_path = format!("{}/{}.{}", app::get_session_folder_path(), id, extension);

        std::fs::write(&output_path, md)?;

        println!("Output is too large to display. Saved to {}", output_path);
    } else {
        println!("{}", md);
    }

    Ok(())
}

pub fn display_markdown(md: impl ToString) -> anyhow::Result<()> {
    display_output(md, "md")
}

pub fn display_text(md: impl ToString) -> anyhow::Result<()> {
    display_output(md, "txt")
}

pub fn display_fatal_error(err: impl ToString) {
    let mut result = Markdown::new();

    result.header2("Error occured while calling the tool");
    result.paragraph(
        "An error occured while calling the tool. Please check the error message below:"
            .to_string(),
    );
    result.paragraph(err.to_string());

    display_output(result, "md").ok();
}

pub fn display_tool_error(header: &str, err: impl ToString) {
    let mut result = Markdown::new();

    result.header2(header);
    result.paragraph(err.to_string());

    display_output(result, "md").ok();
}
