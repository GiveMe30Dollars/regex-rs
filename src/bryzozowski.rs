
use crate::regex_node::*;
use crate::regex_node::RegexNode;

// Literal characters ∂{a} -a-> ε , ∂{a} -b-> ∅ 
// Concatenation ∂{LR} ---> if L is nullable: ∂{L}R | ∂{R} else: ∂{L}R 
// Union ∂{L|R} ---> ∂{L} | ∂{R} 
// Star ∂{R*} ---> ∂{R}R* 
// Epsilon / Empty string ∂{ε} ---> ε 
// Empty set ∂{∅} ---> ∅

pub struct Bryzozowski{
    pub deriv : char,
}

impl Visitor<RegexNode> for Bryzozowski {
    fn visit_literal (&self, c : &char) -> RegexNode {
        if self.deriv == *c {
            RegexNode::epsilon()
        } else {
            RegexNode::empty()
        }
    }
    fn visit_concat (&self, left : &RegexNode, right : &RegexNode) -> RegexNode{
        let dl_r : RegexNode = RegexNode::concat(self.visit(left), right.clone());
        if left.is_nullable() {
            RegexNode::union( dl_r, self.visit(right))
        } else {
            dl_r
        }
    }
    fn visit_union (&self, left : &RegexNode, right : &RegexNode) -> RegexNode {
        RegexNode::union(self.visit(left), self.visit(right))
    }
    fn visit_star (&self, inner : &RegexNode) -> RegexNode {
        RegexNode::union(self.visit(inner), RegexNode::star(inner.clone()))
    }
    fn visit_epsilon (&self) -> RegexNode {
        RegexNode::epsilon()
    }
    fn visit_empty (&self) -> RegexNode {
        RegexNode::empty()
    }
}