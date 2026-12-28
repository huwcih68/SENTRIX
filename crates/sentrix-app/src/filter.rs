//! Closed display-filter grammar. Patterns compile once per query.
use crate::packets::Frame;
use regex::{Regex, RegexBuilder};
use std::{cmp::Ordering, net::IpAddr};
type Result<T> = std::result::Result<T, String>;
pub enum Expr {
    All,
    Protocol(String),
    Compare(String, String, String, Option<Regex>),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
}
fn compare(o: Ordering, op: &str) -> bool {
    match op {
        "==" => o.is_eq(),
        "!=" => !o.is_eq(),
        ">" => o.is_gt(),
        "<" => o.is_lt(),
        ">=" => o.is_ge(),
        "<=" => o.is_le(),
        _ => false,
    }
}
impl Expr {
    pub fn test(&self, f: &Frame) -> bool {
        let h = &f.h;
        match self {
            Self::All => true,
            Self::Not(a) => !a.test(f),
            Self::And(a, b) => a.test(f) && b.test(f),
            Self::Or(a, b) => a.test(f) || b.test(f),
            Self::Protocol(p) => match p.as_str() {
                "ip" => h.ttl.is_some() && h.src.is_some_and(|i| i.is_ipv4()),
                "ipv6" => h.src.is_some_and(|i| i.is_ipv6()),
                _ => h.protocol.eq_ignore_ascii_case(p) || h.transport.eq_ignore_ascii_case(p),
            },
            Self::Compare(k, op, v, re) => {
                let text = |s: &str| match op.as_str() {
                    "contains" => s.contains(v),
                    "matches" => re.as_ref().is_some_and(|r| r.is_match(s)),
                    _ => compare(s.cmp(v), op),
                };
                let num = |n: u32| v.parse::<u32>().is_ok_and(|t| compare(n.cmp(&t), op));
                let ip = |addr: IpAddr| {
                    if matches!(op.as_str(), "contains" | "matches") {
                        text(&addr.to_string())
                    } else {
                        v.parse::<IpAddr>().is_ok_and(|i| compare(addr.cmp(&i), op))
                    }
                };
                let both = |a, b| if op == "!=" { a && b } else { a || b };
                match k.as_str() {
                    "frame.len" => num(f.len),
                    "frame.number" => num(f.no),
                    "frame.protocol" => text(h.protocol),
                    "info" => text(&h.info()),
                    "ip.ttl" => h.ttl.is_some_and(|n| num(n as u32)),
                    "dns.qry.name" => h.query.as_deref().is_some_and(text),
                    "ip.src" if h.ttl.is_some() => h.src.is_some_and(ip),
                    "ip.dst" if h.ttl.is_some() => h.dst.is_some_and(ip),
                    "ip.addr" if h.ttl.is_some() => {
                        both(h.src.is_some_and(ip), h.dst.is_some_and(ip))
                    }
                    _ if k.starts_with("tcp.") && h.transport == "TCP"
                        || k.starts_with("udp.") && h.transport == "UDP" =>
                    {
                        match &k[4..] {
                            "srcport" => num(h.sport as u32),
                            "dstport" => num(h.dport as u32),
                            "flags" => text(&h.flags_text()),
                            _ => both(num(h.sport as u32), num(h.dport as u32)),
                        }
                    }
                    _ => false,
                }
            }
        }
    }
}
struct Parser<'a> {
    tokens: Vec<(usize, &'a str)>,
    i: usize,
    end: usize,
}
impl<'a> Parser<'a> {
    fn pos(&self) -> usize {
        self.tokens.get(self.i).map_or(self.end, |t| t.0) + 1
    }
    fn next(&mut self) -> Result<&'a str> {
        let t = self
            .tokens
            .get(self.i)
            .ok_or_else(|| format!("Expected value @{}", self.pos()))?
            .1;
        self.i += 1;
        Ok(t)
    }
    fn take(&mut self, v: &str) -> bool {
        if self.tokens.get(self.i).is_some_and(|t| t.1 == v) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn or(&mut self) -> Result<Expr> {
        let mut a = self.and()?;
        while self.take("||") {
            a = Expr::Or(Box::new(a), Box::new(self.and()?));
        }
        Ok(a)
    }
    fn and(&mut self) -> Result<Expr> {
        let mut a = self.atom()?;
        while self.take("&&") {
            a = Expr::And(Box::new(a), Box::new(self.atom()?));
        }
        Ok(a)
    }
    fn atom(&mut self) -> Result<Expr> {
        if self.take("!") {
            return Ok(Expr::Not(Box::new(self.atom()?)));
        }
        if self.take("(") {
            let a = self.or()?;
            if !self.take(")") {
                return Err(format!("Expected ) @{}", self.pos()));
            }
            return Ok(a);
        }
        let pos = self.pos();
        let k = self.next()?;
        let numeric = match k {
            "tcp" | "udp" | "dns" | "arp" | "icmp" | "icmpv6" | "tls" | "http" | "ip" | "ipv6"
            | "802.11" => return Ok(Expr::Protocol(k.into())),
            "ip.addr" | "ip.src" | "ip.dst" | "frame.protocol" | "info" | "tcp.flags"
            | "dns.qry.name" => false,
            "frame.len" | "frame.number" | "tcp.port" | "udp.port" | "tcp.srcport"
            | "tcp.dstport" | "udp.srcport" | "udp.dstport" | "ip.ttl" => true,
            _ if k.starts_with(|c: char| c.is_ascii_alphabetic()) => {
                return Err(format!("Unsupported field {k} @{pos}"));
            }
            _ => return Err(format!("Expected field @{pos}")),
        };
        let p = self.pos();
        let op = self.next()?;
        if !matches!(op, "==" | "!=" | ">" | "<" | ">=" | "<=")
            && (numeric || !matches!(op, "contains" | "matches"))
        {
            return Err(format!("Invalid operator @{p}"));
        }
        let p = self.pos();
        let tok = self.next()?;
        if matches!(
            tok,
            "(" | ")" | "&&" | "||" | "!" | "==" | "!=" | "<=" | ">=" | "<" | ">"
        ) {
            return Err(format!("Expected literal @{p}"));
        }
        let v = tok
            .strip_prefix('"')
            .and_then(|t| t.strip_suffix('"'))
            .unwrap_or(tok);
        if numeric && v.parse::<u32>().is_err() {
            return Err(format!("Expected unsigned integer @{p}"));
        }
        if matches!(k, "ip.addr" | "ip.src" | "ip.dst")
            && !matches!(op, "contains" | "matches")
            && v.parse::<IpAddr>().is_err()
        {
            return Err(format!("Invalid IP @{p}"));
        }
        let pattern = if op == "matches" {
            Some(
                RegexBuilder::new(v)
                    .size_limit(256 * 1024)
                    .dfa_size_limit(512 * 1024)
                    .build()
                    .map_err(|_| format!("Invalid or large regex @{p}"))?,
            )
        } else {
            None
        };
        Ok(Expr::Compare(k.into(), op.into(), v.into(), pattern))
    }
}
pub fn parse(s: &str) -> Result<Expr> {
    if s.len() > 2048 {
        return Err("Limit 2048 bytes @2049".into());
    }
    if s.trim().is_empty() {
        return Ok(Expr::All);
    }
    static LEX: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
        Regex::new(r#""[^"]*"|&&|\|\||!=|==|<=|>=|[()!<>]|[^\s"()!<>=&|]+"#).unwrap()
    });
    let mut p = Parser {
        tokens: vec![],
        i: 0,
        end: s.len(),
    };
    let mut end = 0;
    for m in LEX.find_iter(s) {
        if !s[end..m.start()].trim().is_empty() || p.tokens.len() >= 128 {
            return Err(format!("Unexpected input @{}", end + 1));
        }
        p.tokens.push((m.start(), m.as_str()));
        end = m.end();
    }
    if !s[end..].trim().is_empty() {
        return Err(format!("Unexpected input @{}", end + 1));
    }
    let a = p.or()?;
    if p.i != p.tokens.len() {
        return Err(format!("Unexpected token @{}", p.pos()));
    }
    Ok(a)
}
pub fn validate(s: &str) -> String {
    parse(s).err().unwrap_or_default()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grammar() {
        let mut f = Frame::default();
        f.len = 1200;
        f.h.protocol = "TLS";
        f.h.transport = "TCP";
        f.h.dport = 443;
        f.h.src = Some("192.168.1.10".parse().unwrap());
        f.h.ttl = Some(64);
        for q in [
            "tcp && ip.src == 192.168.1.10",
            "tcp.port == 443",
            "frame.len > 1000",
            "tls && !(udp || dns)",
            "frame.protocol matches \"^TL\"",
            "udp || tcp && !http",
            "ip.addr contains \"168.\"",
        ] {
            assert!(parse(q).unwrap().test(&f), "{q}")
        }
        for q in [
            "udp.port != 42",
            "tcp.port != 443",
            "!tcp && tls",
            "ip.dst == 0.0.0.0",
        ] {
            assert!(!parse(q).unwrap().test(&f))
        }
        for q in [
            "tcp ||",
            "(udp",
            "frame.len == 1.2",
            "foo()",
            "tcp; echo",
            "info matches \"[\"",
            "info == \"",
            "tcp | udp",
            "ip.src == bad",
            "tcp.port contains 4",
        ] {
            assert!(parse(q).is_err(), "{q}")
        }
    }
}
