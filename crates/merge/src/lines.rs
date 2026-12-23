//! Files of independent lines: blocks separated by blank lines, each kept
//! with its comment. A line appears once, at its first place.

use std::collections::BTreeSet;

use crate::Fragment;

struct Block {
    comment: Vec<String>,
    lines: Vec<String>,
}

pub(crate) fn merge(fragments: &[Fragment<'_>]) -> String {
    let mut seen = BTreeSet::new();
    let mut blocks: Vec<Block> = Vec::new();
    for fragment in fragments {
        for text in fragment.text.replace("\r\n", "\n").split("\n\n") {
            let (comment, lines): (Vec<String>, Vec<String>) = text
                .lines()
                .map(|line| line.trim_end().to_owned())
                .filter(|line| !line.is_empty())
                .partition(|line| line.starts_with('#'));
            let only_comment = lines.is_empty() && !comment.is_empty();
            let lines: Vec<String> = lines
                .into_iter()
                .filter(|line| seen.insert(line.clone()))
                .collect();
            if lines.is_empty() && !only_comment {
                continue;
            }
            match blocks
                .iter_mut()
                .find(|block| !comment.is_empty() && block.comment == comment)
            {
                Some(block) => block.lines.extend(lines),
                None => blocks.push(Block { comment, lines }),
            }
        }
    }
    let blocks: Vec<String> = blocks
        .into_iter()
        .map(|mut block| {
            block.comment.append(&mut block.lines);
            block.comment.join("\n")
        })
        .collect();
    blocks.join("\n\n") + "\n"
}
