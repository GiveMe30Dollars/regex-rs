#![allow(unused_imports)]
use std::io::{self, Write};

mod regex_node;
mod bryzozowski;
mod matcher;

use regex_node::*;
use bryzozowski::*;
use matcher::*;

fn main() {
    // Pattern: a(b|c)*d
    let test = RegexNode::concat(
        RegexNode::concat(
            RegexNode::literal('a'),
            RegexNode::star(
                RegexNode::union(
                    RegexNode::literal('b'),
                    RegexNode::literal('c')
                )
            )
        ),
        RegexNode::literal('d')
    );
    test.show();

    println!("ad   : {}", match_regex(&test, "ad"));
    println!("acbcd: {}", match_regex(&test, "acbcd"));
    println!("abrac: {}", match_regex(&test, "abrac"));
    println!("lorem: {}", match_regex(&test, "lorem"));
}
