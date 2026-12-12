use std::collections::HashMap;

use super::Files;
use crate::compile::compiler::DocumentStats;
use crate::compile::latex::{is_latex_file, split_document, strip_comments};

const MAIN_FILE: &str = "latex-pages.typ";
const PAGES_FILE: &str = "latex-pages.pdf";
const SPACED_SYMBOLS: &[char] = &['{', '}', '[', ']', '$', '&', '~', '^', '_', '#'];

pub fn typst_pages(pdf: Vec<u8>) -> Result<(String, Files), String> {
    let document = hayro_syntax::Pdf::new(pdf.clone()).map_err(|_| "The LaTeX output is not a readable PDF".to_string())?;
    let markup: String = document
        .pages()
        .iter()
        .enumerate()
        .map(|(index, page)| {
            let (width, height) = page.render_dimensions();
            let number = index + 1;
            format!(
                "#page(width: {width}pt, height: {height}pt, margin: 0pt)[#image(\"{PAGES_FILE}\", page: {number}, width: 100%, height: 100%, fit: \"stretch\")]\n"
            )
        })
        .collect();
    if markup.is_empty() {
        return Err("The LaTeX document has no pages".to_string());
    }
    let files = HashMap::from([(MAIN_FILE.to_string(), markup.into_bytes()), (PAGES_FILE.to_string(), pdf)]);
    Ok((MAIN_FILE.to_string(), files))
}

fn readable_text(latex: &str) -> String {
    let mut text = String::with_capacity(latex.len());
    let mut characters = latex.chars().peekable();
    while let Some(character) = characters.next() {
        if character == '\\' {
            let mut skipped_name = false;
            while characters.peek().is_some_and(|next| next.is_ascii_alphabetic()) {
                characters.next();
                skipped_name = true;
            }
            if !skipped_name {
                characters.next();
            }
            text.push(' ');
        } else if SPACED_SYMBOLS.contains(&character) {
            text.push(' ');
        } else {
            text.push(character);
        }
    }
    text
}

pub fn source_stats(entrypoint: &str, files: &Files) -> DocumentStats {
    let mut text = String::new();
    for (path, bytes) in files.iter().filter(|(path, _)| is_latex_file(path)) {
        let source = strip_comments(&String::from_utf8_lossy(bytes));
        let content = if path == entrypoint { split_document(&source).1 } else { source.as_str() };
        text.push_str(&readable_text(content));
        text.push('\n');
    }
    DocumentStats {
        pages: 0,
        words: text.split_whitespace().count(),
        characters: text.chars().filter(|character| !character.is_whitespace()).count(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_document_text_is_counted() {
        let source = "\\title{Not counted}\n\\begin{document}\nTwo \\textbf{words} % hidden\n\\end{document}";
        let files = HashMap::from([("main.tex".to_string(), source.as_bytes().to_vec())]);
        let stats = source_stats("main.tex", &files);
        assert_eq!((stats.words, stats.characters), (2, 8));
    }
}
