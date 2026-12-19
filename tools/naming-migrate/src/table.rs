//! The std table as data (`tools/naming-table.py --json`).

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    /// A function that gets its proposed full name.
    Fn,
    /// A lowercase std function a `constructor fn` replaces (`heap_of`): its callers become the type-named call; its declaration is P6a's.
    CtorFn,
    /// A std type-named head (a `ctor_fn` row with a capitalized `old`): P6a rewrites it in place; its callers are the sugar and do not change.
    Typed,
    /// An effect or handler member renamed.
    Effect,
    /// A `rename fn` alias that goes with the declaration.
    RenameFn,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub kind: RowKind,
    pub module: String,
    pub line: usize,
    pub old: String,
    /// The proposed full name (`Int.tag`, `in_close`, `(dropped)`).
    pub new: String,
}

impl Row {
    /// The last segment of the new name.
    pub fn new_base(&self) -> &str {
        self.new.rsplit('.').next().unwrap_or(&self.new)
    }

    pub fn dropped(&self) -> bool {
        self.new == "(dropped)"
    }

    /// Whether the declaration's text changes.
    pub fn changes_declaration(&self) -> bool {
        match self.kind {
            RowKind::Fn | RowKind::Effect => self.dropped() || self.new != self.old || (self.module == "std.core.range" && self.old == "range"),
            RowKind::RenameFn => true,
            RowKind::CtorFn | RowKind::Typed => false,
        }
    }

    /// Whether a name token that is not the declaration's own name (an alias) changes: any row that moves the declaration.
    pub fn changes_callers_or_aliased(&self) -> bool {
        match self.kind {
            RowKind::Fn | RowKind::Effect => self.dropped() || self.new != self.old,
            RowKind::CtorFn => true,
            RowKind::Typed | RowKind::RenameFn => false,
        }
    }

    /// For a `CtorFn` row: the type-named callee its callers write, `Mut Deque` for `Deque.Mut.new`.
    pub fn ctor_callee(&self) -> Option<String> {
        if self.kind != RowKind::CtorFn {
            return None;
        }
        let mut parts: Vec<&str> = self.new.split('.').collect();
        parts.pop()?;
        let ty = *parts.first()?;
        let mut words: Vec<&str> = parts[1..].to_vec();
        words.push(ty);
        Some(words.join(" "))
    }

    /// Whether a caller's name changes: the base name moves, or the row is a constructor.
    pub fn changes_callers(&self) -> bool {
        match self.kind {
            RowKind::Fn | RowKind::Effect => self.dropped() || self.new_base() != self.old,
            RowKind::CtorFn => true,
            RowKind::Typed | RowKind::RenameFn => false,
        }
    }
}

pub struct Table {
    pub rows: Vec<Row>,
    by_module: HashMap<String, Vec<usize>>,
}

impl Table {
    pub fn empty() -> Table {
        Table { rows: Vec::new(), by_module: HashMap::new() }
    }

    pub fn parse(json: &str) -> Result<Table, String> {
        let value: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("table: {e}"))?;
        let array = value.as_array().ok_or("table: not an array")?;
        let mut rows = Vec::new();
        for item in array {
            let field = |k: &str| item.get(k).and_then(|v| v.as_str()).ok_or(format!("table: row without `{k}`: {item}"));
            let kind = match field("kind")? {
                "fn" => RowKind::Fn,
                "ctor_fn" if item.get("old").and_then(|v| v.as_str()).is_some_and(|o| o.starts_with(|c: char| c.is_uppercase())) => RowKind::Typed,
                "ctor_fn" => RowKind::CtorFn,
                "effect" => RowKind::Effect,
                "rename_fn" => RowKind::RenameFn,
                other => return Err(format!("table: unknown kind `{other}`")),
            };
            rows.push(Row {
                kind,
                module: field("module")?.to_string(),
                line: item.get("line").and_then(|v| v.as_u64()).ok_or("table: row without `line`")? as usize,
                old: field("old")?.to_string(),
                new: field("new")?.to_string(),
            });
        }
        Ok(Table::from_rows(rows))
    }

    pub fn from_rows(rows: Vec<Row>) -> Table {
        let mut by_module: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, r) in rows.iter().enumerate() {
            by_module.entry(r.module.clone()).or_default().push(i);
        }
        Table { rows, by_module }
    }

    pub fn of_module(&self, module: &str) -> Vec<&Row> {
        self.by_module.get(module).map(|v| v.iter().map(|&i| &self.rows[i]).collect()).unwrap_or_default()
    }

    /// The old base names whose callers change, for the notes about names the tool cannot see.
    pub fn renamed_bases(&self) -> std::collections::BTreeSet<String> {
        self.rows.iter().filter(|r| r.changes_callers() && !r.dropped()).map(|r| r.old.clone()).collect()
    }
}
