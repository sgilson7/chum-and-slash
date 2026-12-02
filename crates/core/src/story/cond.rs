//! Ported from story-lab, `crates/core/src/story/cond.rs`, at commit 7b4cb75
//! (the kit's MANIFEST.json). Both projects are Sam's (T41).
//!
//! The condition language (plan A2): comparisons of a story variable or a
//! fight measure with a whole number, joined by `and`, `or` and `not`, with
//! brackets. `true` always holds; it marks a fallback scene or answer.
//!
//! ```text
//! fight.brutal >= 2 and not (trust_convoy < 1 or fight.won == 0)
//! ```

/// The fight measures a condition may read, in a fixed order, with the
/// largest value each can take. `won` is 1 or 0; `grade` is the style grade,
/// S = 4 down to D = 0.
pub const FIGHT: &[(&str, i32)] = &[
    ("won", 1),
    ("brutal", 20),
    ("merciful", 20),
    ("grade", 4),
    ("hits_taken", 50),
];

/// What a name in a condition refers to, once the story's variables are known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ref {
    Var(usize),
    Fight(usize),
    /// a name that is neither a variable nor a fight measure (check 3)
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Op {
    fn holds(self, a: i32, b: i32) -> bool {
        match self {
            Op::Eq => a == b,
            Op::Ne => a != b,
            Op::Lt => a < b,
            Op::Le => a <= b,
            Op::Gt => a > b,
            Op::Ge => a >= b,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    True,
    Cmp { name: String, at: Ref, op: Op, n: i32 },
    Not(Box<Expr>),
    And(Vec<Expr>),
    Or(Vec<Expr>),
}

/// The values a condition is read against: the story's variables, in the
/// order the story declares them, and the fight's measures in `FIGHT` order.
pub struct Env<'a> {
    pub vars: &'a [i32],
    pub fight: &'a [i32],
}

impl Expr {
    pub fn eval(&self, ctx: &Env) -> bool {
        match self {
            Expr::True => true,
            Expr::Cmp { at, op, n, .. } => match at {
                Ref::Var(i) => op.holds(ctx.vars[*i], *n),
                Ref::Fight(i) => op.holds(ctx.fight[*i], *n),
                Ref::Unknown => false,
            },
            Expr::Not(e) => !e.eval(ctx),
            Expr::And(es) => es.iter().all(|e| e.eval(ctx)),
            Expr::Or(es) => es.iter().any(|e| e.eval(ctx)),
        }
    }

    /// Every comparison in the condition: its name, what it refers to, and
    /// the number it compares with.
    pub fn comparisons(&self) -> Vec<(&str, Ref, i32)> {
        let mut out = Vec::new();
        self.collect(&mut out);
        out
    }

    fn collect<'a>(&'a self, out: &mut Vec<(&'a str, Ref, i32)>) {
        match self {
            Expr::True => {}
            Expr::Cmp { name, at, n, .. } => out.push((name.as_str(), *at, *n)),
            Expr::Not(e) => e.collect(out),
            Expr::And(es) | Expr::Or(es) => es.iter().for_each(|e| e.collect(out)),
        }
    }
}

/// Parses a condition, resolving each name against the story's variables.
/// An unknown name parses, as `Ref::Unknown`, so check 3 can name it.
pub fn parse(src: &str, vars: &[String]) -> Result<Expr, String> {
    let toks = tokens(src)?;
    let mut p = Parser { toks, at: 0, vars };
    let e = p.or()?;
    if p.at != p.toks.len() {
        return Err(format!("unexpected \"{}\" in \"{src}\"", p.toks[p.at]));
    }
    Ok(e)
}

fn tokens(src: &str) -> Result<Vec<String>, String> {
    let c: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch == '(' || ch == ')' {
            out.push(ch.to_string());
            i += 1;
        } else if "=!<>".contains(ch) {
            let two = i + 1 < c.len() && c[i + 1] == '=';
            let t: String = if two {
                [ch, '='].iter().collect()
            } else {
                ch.to_string()
            };
            if t == "=" || t == "!" {
                return Err(format!("\"{t}\" is not an operator in \"{src}\"; use == or !="));
            }
            i += t.len();
            out.push(t);
        } else if ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == '-' {
            let s = i;
            while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_' || c[i] == '.' || c[i] == '-') {
                i += 1;
            }
            out.push(c[s..i].iter().collect());
        } else {
            return Err(format!("unexpected \"{ch}\" in \"{src}\""));
        }
    }
    Ok(out)
}

struct Parser<'a> {
    toks: Vec<String>,
    at: usize,
    vars: &'a [String],
}

impl Parser<'_> {
    fn peek(&self) -> Option<&str> {
        self.toks.get(self.at).map(String::as_str)
    }

    fn next(&mut self) -> Result<String, String> {
        let t = self
            .toks
            .get(self.at)
            .cloned()
            .ok_or("a condition ends too soon")?;
        self.at += 1;
        Ok(t)
    }

    fn or(&mut self) -> Result<Expr, String> {
        let mut es = vec![self.and()?];
        while self.peek() == Some("or") {
            self.at += 1;
            es.push(self.and()?);
        }
        Ok(if es.len() == 1 { es.remove(0) } else { Expr::Or(es) })
    }

    fn and(&mut self) -> Result<Expr, String> {
        let mut es = vec![self.not()?];
        while self.peek() == Some("and") {
            self.at += 1;
            es.push(self.not()?);
        }
        Ok(if es.len() == 1 {
            es.remove(0)
        } else {
            Expr::And(es)
        })
    }

    fn not(&mut self) -> Result<Expr, String> {
        if self.peek() == Some("not") {
            self.at += 1;
            return Ok(Expr::Not(Box::new(self.not()?)));
        }
        self.atom()
    }

    fn atom(&mut self) -> Result<Expr, String> {
        let t = self.next()?;
        if t == "(" {
            let e = self.or()?;
            if self.next()? != ")" {
                return Err("a bracket is not closed".into());
            }
            return Ok(e);
        }
        if t == "true" {
            return Ok(Expr::True);
        }
        let op = match self.next()?.as_str() {
            "==" => Op::Eq,
            "!=" => Op::Ne,
            "<" => Op::Lt,
            "<=" => Op::Le,
            ">" => Op::Gt,
            ">=" => Op::Ge,
            other => return Err(format!("\"{other}\" is not a comparison after \"{t}\"")),
        };
        let raw = self.next()?;
        let n: i32 = raw
            .parse()
            .map_err(|_| format!("\"{raw}\" is not a whole number after \"{t}\""))?;
        Ok(Expr::Cmp {
            at: resolve(&t, self.vars),
            name: t,
            op,
            n,
        })
    }
}

/// What a name refers to: `fight.<measure>` or a declared variable.
pub fn resolve(name: &str, vars: &[String]) -> Ref {
    if let Some(m) = name.strip_prefix("fight.") {
        return FIGHT
            .iter()
            .position(|(f, _)| *f == m)
            .map_or(Ref::Unknown, Ref::Fight);
    }
    vars.iter().position(|v| v == name).map_or(Ref::Unknown, Ref::Var)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> Vec<String> {
        vec!["trust".into(), "fled".into()]
    }

    #[test]
    fn condition_parses_and_evaluates() {
        let e = parse("fight.brutal >= 2 and not (trust < 1 or fight.won == 0)", &vars()).unwrap();
        // fight order: won, brutal, merciful, grade, hits_taken
        let won_brutal = [1, 3, 0, 2, 0];
        let lost_brutal = [0, 3, 0, 2, 0];
        let won_mild = [1, 1, 0, 2, 0];
        // trust 2: brutal 3 >= 2, and neither trust < 1 nor lost: holds
        assert!(e.eval(&Env {
            vars: &[2, 0],
            fight: &won_brutal
        }));
        // lost: the bracket holds, so not(...) fails
        assert!(!e.eval(&Env {
            vars: &[2, 0],
            fight: &lost_brutal
        }));
        // brutal 1 < 2
        assert!(!e.eval(&Env {
            vars: &[2, 0],
            fight: &won_mild
        }));
        // trust 0 < 1
        assert!(!e.eval(&Env {
            vars: &[0, 0],
            fight: &won_brutal
        }));
    }

    #[test]
    fn unknown_names_parse_as_unknown() {
        let e = parse("trsut == 1", &vars()).unwrap();
        assert_eq!(e.comparisons(), vec![("trsut", Ref::Unknown, 1)]);
        assert_eq!(
            parse("fight.rage > 0", &vars()).unwrap().comparisons()[0].1,
            Ref::Unknown
        );
    }

    #[test]
    fn malformed_conditions_are_refused_with_a_reason() {
        assert!(parse("trust = 1", &vars()).unwrap_err().contains("use == or !="));
        assert!(parse("trust == one", &vars())
            .unwrap_err()
            .contains("not a whole number"));
        assert!(parse("(trust == 1", &vars()).is_err());
    }
}
