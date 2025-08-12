
use crate::bryzozowski::*;
use crate::regex_node::*;

pub fn match_regex(regex : &RegexNode, target : &str) -> bool {
    let mut recur = regex.clone();
    for c in target.chars() {
        recur = Bryzozowski{deriv: c}.visit(&recur);
    }
    return recur.is_nullable();
}