pub(super) struct Step;
pub(in crate::lint) struct RestrictedVisibility;

mod inline {
    use super::Step;
}

use self::inline::Any;
use super::super::other::Item;
use crate::other::Item as OutsideFolder;
use std::fs;
use unknown::zizmor::Item as ExternalCrate;
use ::zizmor::Item as LeadingColon;
use Step as LocalItem;
