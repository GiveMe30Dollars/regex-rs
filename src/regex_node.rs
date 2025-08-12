
#[derive(Clone)]
#[derive(Debug)]
pub enum RegexNode {
    Literal(char),
    Concat(Box<RegexNode>, Box<RegexNode>),
    Union(Box<RegexNode>, Box<RegexNode>),
    Star(Box<RegexNode>),
    Epsilon,
    Empty,
}
impl RegexNode {
    pub fn is_nullable(&self) -> bool{
        // returns whether this expression could match an empty string
        match self {
            RegexNode::Literal(_)
                => false,
            RegexNode::Concat(left, right)
                => (*left).is_nullable() && (*right).is_nullable(),
            RegexNode::Union(left, right)
                => (*left).is_nullable() || (*right).is_nullable(),
            RegexNode::Star(_)
                => true,
            RegexNode::Epsilon => true,
            RegexNode::Empty   => false,
        }
    }
    pub fn show(&self) {
        println!("{:#?}", self);
    }

    // -- CONSTRUCTORS --
    pub fn literal(c : char) -> RegexNode {
        RegexNode::Literal(c)
    }
    pub fn concat(left : RegexNode, right : RegexNode) -> RegexNode {
        RegexNode::Concat(Box::new(left), Box::new(right))
    }
    pub fn union(left : RegexNode, right : RegexNode) -> RegexNode {
        RegexNode::Union(Box::new(left), Box::new(right))
    }
    pub fn star(inner : RegexNode) -> RegexNode {
        RegexNode::Star(Box::new(inner))
    }
    pub fn epsilon() -> RegexNode {
        RegexNode::Epsilon
    }
    pub fn empty() -> RegexNode {
        RegexNode::Empty
    }
}

pub trait Visitor<T> {
    fn visit (&self, target : &RegexNode) -> T {
        match target {
            RegexNode::Literal(c)
                => self.visit_literal(c),
            RegexNode::Concat(left, right)
                => self.visit_concat(left, right),
            RegexNode::Union(left, right)
                => self.visit_union(left, right),
            RegexNode::Star(inner)
                => self.visit_star(inner),
            RegexNode::Epsilon
                => self.visit_epsilon(),
            RegexNode::Empty
                => self.visit_empty(),
        }
    }

    fn visit_literal (&self, c : &char) -> T;
    fn visit_concat (&self, left : &RegexNode, right : &RegexNode) -> T;
    fn visit_union (&self, left : &RegexNode, right : &RegexNode) -> T;
    fn visit_star (&self, inner : &RegexNode) -> T;
    fn visit_epsilon (&self) -> T;
    fn visit_empty (&self) -> T;
}