use syn::ext::IdentExt;
use syn::visit::Visit;
use syn::{Attribute, Expr, ExprLit, ItemMod, ItemUse, Lit, Meta, UseTree};

pub(super) type UsePath = Vec<String>;

/// Content of a module, from a file or an inline `mod`.
#[derive(Default)]
pub(super) struct Scope {
    pub(super) uses: Vec<UsePath>,
    pub(super) children: Vec<Child>,
}

pub(super) struct Child {
    pub(super) name: String,
    pub(super) path_attribute: Option<String>,
    /// `None` when the content is in another file.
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
        let inline_scope = item.content.as_ref().map(|(_, items)| {
            let mut scope = Self::default();
            for item in items {
                scope.visit_item(item);
            }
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
            self.uses.extend(use_paths(&item.tree));
        }
    }
}

fn path_attribute(attribute: &Attribute) -> Option<String> {
    match &attribute.meta {
        Meta::NameValue(meta) if meta.path.is_ident("path") => match &meta.value {
            Expr::Lit(ExprLit {
                lit: Lit::Str(path),
                ..
            }) => Some(path.value()),
            _ => None,
        },
        _ => None,
    }
}

fn use_paths(tree: &UseTree) -> Vec<UsePath> {
    match tree {
        UseTree::Path(path) => use_paths(&path.tree)
            .into_iter()
            .map(|mut segments| {
                segments.insert(0, path.ident.unraw().to_string());
                segments
            })
            .collect(),
        UseTree::Name(name) => vec![vec![name.ident.unraw().to_string()]],
        UseTree::Rename(rename) => vec![vec![rename.ident.unraw().to_string()]],
        UseTree::Glob(_) => vec![vec![]],
        UseTree::Group(group) => group.items.iter().flat_map(use_paths).collect(),
    }
}
