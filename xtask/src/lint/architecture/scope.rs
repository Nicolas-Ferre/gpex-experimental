use syn::ext::IdentExt;
use syn::visit::{self, Visit};
use syn::{Attribute, Expr, ExprLit, Ident, ItemMod, ItemUse, Lit, UseTree};

pub(super) struct Use {
    pub(super) path: Vec<String>,
    /// Name brought into scope, `None` for a glob.
    pub(super) name: Option<String>,
}

/// Content of a module, from a file or an inline `mod`.
#[derive(Default)]
pub(super) struct Scope {
    pub(super) uses: Vec<Use>,
    pub(super) children: Vec<Child>,
}

pub(super) struct Child {
    pub(super) name: String,
    pub(super) path_attribute: Option<String>,
    pub(super) inline_scope: Option<Scope>,
}

impl Scope {
    pub(super) fn parse(content: &str) -> syn::Result<Self> {
        let mut scope = Self::default();
        scope.visit_file(&syn::parse_file(content)?);
        Ok(scope)
    }
}

impl Visit<'_> for Scope {
    fn visit_item_mod(&mut self, item: &ItemMod) {
        let inline_scope = item.content.is_some().then(|| {
            let mut scope = Self::default();
            visit::visit_item_mod(&mut scope, item);
            scope
        });
        self.children.push(Child {
            name: item.ident.unraw().to_string(),
            path_attribute: item.attrs.iter().find_map(path_attribute),
            inline_scope,
        });
    }

    fn visit_item_use(&mut self, item: &ItemUse) {
        // A leading `::` always targets an external crate.
        if item.leading_colon.is_none() {
            self.uses.extend(uses(&item.tree));
        }
    }
}

fn path_attribute(attribute: &Attribute) -> Option<String> {
    let meta = attribute.meta.require_name_value().ok()?;
    match &meta.value {
        Expr::Lit(ExprLit {
            lit: Lit::Str(path),
            ..
        }) if meta.path.is_ident("path") => Some(path.value()),
        _ => None,
    }
}

fn uses(tree: &UseTree) -> Vec<Use> {
    match tree {
        UseTree::Path(path) => uses(&path.tree)
            .into_iter()
            .map(|item| prefixed(&path.ident, item))
            .collect(),
        UseTree::Name(name) => vec![named(&name.ident, &name.ident)],
        UseTree::Rename(rename) => vec![named(&rename.ident, &rename.rename)],
        UseTree::Glob(_) => vec![Use {
            path: Vec::new(),
            name: None,
        }],
        UseTree::Group(group) => group.items.iter().flat_map(uses).collect(),
    }
}

fn named(segment: &Ident, name: &Ident) -> Use {
    Use {
        path: vec![segment.unraw().to_string()],
        name: Some(name.unraw().to_string()),
    }
}

fn prefixed(segment: &Ident, item: Use) -> Use {
    let segment = segment.unraw().to_string();
    Use {
        path: [vec![segment.clone()], item.path].concat(),
        // `a::{self}` brings `a` into scope.
        name: item
            .name
            .map(|name| if name == "self" { segment } else { name }),
    }
}
