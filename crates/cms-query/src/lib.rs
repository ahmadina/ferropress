//! Parse query vars, resolve the singular request, and load a row by id.
//!
//! Domain crates depend on this crate, not on a driver (ADR-0004). Contracts:
//! `contracts/query/p.md`, `contracts/query/page-id.md`,
//! `contracts/query/name.md`, `contracts/query/pagename.md`,
//! `contracts/query/attachment.md`, `contracts/query/singular.md`,
//! `contracts/query/load-id.md`, `contracts/query/load-path.md`,
//! `contracts/query/load-name.md`, `contracts/query/date.md`,
//! `contracts/query/time.md`, `contracts/query/search.md`,
//! `contracts/query/author.md`, `contracts/query/view.md`,
//! `contracts/query/preview.md`, `contracts/query/comment-feed.md`,
//! `contracts/query/probe.md`, `contracts/query/category.md`,
//! `contracts/query/tag.md`, `contracts/query/archive.md`,
//! `contracts/query/home.md`, `contracts/query/tax.md`,
//! `contracts/query/not-found.md`, `contracts/query/embed.md`,
//! `contracts/query/title.md`, `contracts/query/menu.md`,
//! `contracts/query/status.md`, `contracts/query/type.md`,
//! `contracts/query/type-archive.md`, `contracts/query/front.md`,
//! `contracts/query/admin.md`, `contracts/query/rest.md`,
//! `contracts/query/privacy.md`, `contracts/query/non-scalar.md`,
//! `contracts/query/page-limit.md`, `contracts/query/feed-limit.md`,
//! `contracts/query/fields.md`, `contracts/query/found-rows.md`,
//! `contracts/query/post-ids.md`, `contracts/query/post-names.md`,
//! `contracts/query/parent-ids.md`, `contracts/query/author-ids.md`. Filters,
//! hooks and PHP-visible names are
//! not here.
//!
//! # Examples
//!
//! ```
//! use cms_query::{
//!     AttachmentInput, AttachmentVar, NameVar, PageNameVar, PageVar, PostVar, Singular,
//! };
//!
//! let parsed = PostVar::parse(Some(b"12"));
//! assert!(parsed.is_single());
//! assert_eq!(parsed.value(), 12);
//! assert!(!parsed.is_not_found());
//! assert!(PostVar::parse_non_scalar().is_not_found());
//! assert!(PageVar::parse(Some(b"-4")).is_page());
//! assert!(NameVar::parse(Some(b" hello ")).is_single());
//! assert!(PageNameVar::parse(Some(b" about ")).is_page());
//! let attach = AttachmentVar::parse(AttachmentInput::new().attachment(b"file"));
//! assert!(attach.is_attachment());
//! let flags = Singular::resolve(
//!     &attach,
//!     &NameVar::parse(Some(b"n")),
//!     PostVar::parse(Some(b"1")),
//!     &PageNameVar::parse(None),
//!     PageVar::parse(None),
//! );
//! assert!(flags.is_attachment());
//! assert!(flags.is_singular());
//! let date = cms_query::DateFlags::resolve(cms_query::DateParts::parse(
//!     Some(b"2026"),
//!     Some(b"5"),
//!     None,
//! ));
//! assert!(date.is_month());
//! assert!(!date.is_year());
//! let time = cms_query::DateFlags::resolve_all(
//!     &cms_query::DateParts::parse(None, None, None),
//!     &cms_query::StampVar::parse(Some(b"2026051512")),
//!     cms_query::WeekVar::parse(None),
//!     cms_query::TimeParts::parse(None, None, None),
//! );
//! assert!(time.is_time());
//! assert!(time.is_date());
//! assert!(cms_query::SearchVar::parse(Some(b"")).is_search());
//! assert!(!cms_query::SearchVar::parse(None).is_search());
//! assert!(cms_query::AuthorVar::parse(Some(b"1"), None).is_author());
//! assert!(!cms_query::AuthorVar::parse(Some(b"0"), None).is_author());
//! assert_eq!(
//!     cms_query::AuthorVar::parse(Some(b"1,-2"), None).not_in(),
//!     b"2"
//! );
//! let view = cms_query::ViewVar::parse(Some(b"rss2"), None, None, Some(b"2"), None);
//! assert!(view.is_feed());
//! assert!(view.is_paged());
//! let comments =
//!     cms_query::ViewVar::parse(Some(b"comments-rss2"), None, None, None, None);
//! assert_eq!(comments.feed(), b"rss2");
//! assert!(comments.is_comment_feed(None, false, false));
//! assert!(comments.is_comment_feed(None, false, true));
//! assert!(!view.is_comment_feed(None, false, true));
//! assert!(cms_query::PreviewVar::parse(Some(b"true")).is_preview());
//! assert!(!cms_query::PreviewVar::parse(None).is_preview());
//! let probe = cms_query::ProbeVar::parse(Some(b"1"), Some(b"1"), None);
//! assert!(probe.is_robots());
//! assert!(!probe.is_favicon());
//! assert!(cms_query::CategoryVar::parse(Some(b"1,-2"), None).is_category());
//! assert!(!cms_query::CategoryVar::parse(Some(b"-1"), None).is_category());
//! assert!(cms_query::CategoryVar::parse(None, Some(b"news")).is_category());
//! assert!(!cms_query::CategoryVar::parse(None, Some(b"0")).is_category());
//! assert_eq!(
//!     cms_query::CategoryVar::parse(None, Some(b"news/child")).name(),
//!     b"child"
//! );
//! assert!(
//!     cms_query::CategoryVar::parse_lists(
//!         None,
//!         None,
//!         cms_query::CategoryLists::new().in_ids(&[b"1"]),
//!     )
//!     .is_category()
//! );
//! assert!(cms_query::TagVar::parse(Some(b"0"), None).is_tag());
//! assert!(!cms_query::TagVar::parse(None, Some(b"0")).is_tag());
//! assert!(
//!     cms_query::TagVar::parse_lists(
//!         None,
//!         None,
//!         cms_query::TagLists::new().in_ids(&[b"1"]),
//!     )
//!     .is_tag()
//! );
//! assert!(
//!     cms_query::TagVar::parse_slugs(
//!         None,
//!         None,
//!         cms_query::TagLists::new(),
//!         cms_query::TagSlugLists::new().in_slugs(&[b"news"]),
//!     )
//!     .is_tag()
//! );
//! let archive = cms_query::Archive::resolve(
//!     cms_query::DateFlags::resolve(cms_query::DateParts::parse(
//!         Some(b"2026"),
//!         None,
//!         None,
//!     )),
//!     &cms_query::AuthorVar::parse(None, None),
//!     &cms_query::CategoryVar::parse(None, None),
//!     &cms_query::TagVar::parse(None, None),
//!     &cms_query::TaxVar::parse(None, None),
//!     cms_query::TypeArchive::none(),
//! );
//! assert!(archive.is_archive());
//! let home = cms_query::Home::resolve(
//!     cms_query::Singular::None,
//!     cms_query::Archive::resolve(
//!         cms_query::DateFlags::resolve(cms_query::DateParts::parse(None, None, None)),
//!         &cms_query::AuthorVar::parse(None, None),
//!         &cms_query::CategoryVar::parse(None, None),
//!         &cms_query::TagVar::parse(None, None),
//!         &cms_query::TaxVar::parse(None, None),
//!         cms_query::TypeArchive::none(),
//!     ),
//!     &cms_query::SearchVar::parse(None),
//!     &cms_query::ViewVar::parse(None, None, None, None, None),
//!     &cms_query::ProbeVar::parse(None, None, None),
//!     cms_query::Admin::none(),
//!     cms_query::RestMain::none(),
//! );
//! assert!(home.is_home());
//! assert!(cms_query::TaxVar::parse(Some(b"genre"), Some(b"jazz")).is_tax());
//! assert!(!cms_query::TaxVar::parse(Some(b"category"), Some(b"news")).is_tax());
//! assert!(
//!     cms_query::TaxVar::parse_query(
//!         None,
//!         None,
//!         &[cms_query::TaxClause::new(b"category")],
//!     )
//!     .is_category()
//! );
//! assert!(
//!     !cms_query::TaxVar::parse_nodes(
//!         None,
//!         None,
//!         &[cms_query::TaxNode::Group(&[cms_query::TaxNode::Clause(
//!             cms_query::TaxClause::new(b"post_tag"),
//!         )])],
//!     )
//!     .is_tag()
//! );
//! assert!(
//!     cms_query::TaxVar::parse_registered(
//!         None,
//!         None,
//!         &[],
//!         &[cms_query::RegisteredTax::new(b"genre", b"genre").value(b"jazz")],
//!     )
//!     .is_tax()
//! );
//! assert!(
//!     cms_query::NotFound::resolve(
//!         &cms_query::ErrorVar::parse(Some(b"404")),
//!         cms_query::PostVar::parse(None),
//!         cms_query::DateFlags::resolve(cms_query::DateParts::parse(None, None, None)),
//!     )
//!     .is_404()
//! );
//! let embed = cms_query::ViewVar::parse(None, Some(b"true"), None, None, None);
//! assert!(embed.is_embed());
//! assert!(!embed.is_embed_for(false, false));
//! assert!(embed.is_embed_for(true, false));
//! assert_eq!(cms_query::TitleVar::parse(Some(b" Hello ")).as_bytes(), b"Hello");
//! assert_eq!(cms_query::MenuVar::parse(Some(b"0")).value(), Some(0));
//! assert_eq!(cms_query::StatusVar::parse(Some(b"publish")).as_bytes(), b"publish");
//! assert_eq!(cms_query::TypeVar::parse(Some(b"Post")).as_bytes(), b"post");
//! assert!(
//!     cms_query::TypeArchive::resolve(
//!         &cms_query::TypeVar::parse(Some(b"book")),
//!         Some(b"1"),
//!     )
//!     .is_type_archive()
//! );
//! let front = cms_query::Front::resolve(
//!     home,
//!     cms_query::PageVar::parse(None),
//!     cms_query::FrontOptions::new().show_on_front(b"posts"),
//!     &[],
//!     cms_query::FrontPages::new(),
//! );
//! assert!(front.is_front_page());
//! assert!(!front.is_privacy_policy());
//! let reset = cms_query::NotFoundFlags::apply(true);
//! assert!(reset.is_404());
//! assert!(reset.is_feed());
//! let limit = cms_query::PageLimit::resolve(None, None, None, None, b"10", false);
//! assert_eq!(limit.per_page(), 10);
//! assert!(!limit.is_nopaging());
//! assert_eq!(
//!     cms_query::PageLimit::resolve(Some(b"-1"), None, None, None, b"10", false).per_page(),
//!     -1
//! );
//! let feed = limit.for_feed(None, b"7").with_comments(None, b"50");
//! assert_eq!(feed.per_page(), 7);
//! assert!(!feed.is_nopaging());
//! assert_eq!(feed.comments_per_page(), 50);
//! assert!(cms_query::FieldVar::parse(None).is_row());
//! assert!(cms_query::FieldVar::parse(Some(b"ids")).is_id());
//! assert!(!cms_query::FoundRows::parse(None).is_skipped());
//! assert!(cms_query::FoundRows::parse(Some(b"1")).is_skipped());
//! assert_eq!(cms_query::PostIds::parse(&[b"3", b"1"], &[]).in_ids(), b"1,3");
//! assert_eq!(
//!     cms_query::PostIds::parse(&[], &[b"10", b"2"]).not_in(),
//!     b"10,2"
//! );
//! assert_eq!(
//!     cms_query::PostNames::parse(&[b"zeta", b"alpha"]).as_bytes(),
//!     b"alpha,zeta"
//! );
//! assert_eq!(
//!     cms_query::ParentIds::parse(Some(b"4"), &[], &[]).parent(),
//!     Some(4)
//! );
//! ```

mod admin;
mod archive;
mod attachment_var;
mod author_var;
mod basename;
mod category_var;
mod date_var;
mod error;
mod field_var;
mod found_rows;
mod front;
mod home;
mod load;
mod menu_var;
mod name_var;
mod not_found;
mod page_limit;
mod page_name_var;
mod page_var;
mod parent_ids;
mod post_ids;
mod post_names;
mod post_var;
mod preview_var;
mod probe_var;
mod rest;
mod search_var;
mod singular;
mod status_var;
mod tag_var;
mod tax_var;
mod title_var;
mod type_var;
mod view_var;

pub use admin::Admin;
pub use archive::Archive;
pub use attachment_var::{AttachmentInput, AttachmentVar};
pub use author_var::{AuthorLists, AuthorVar};
pub use category_var::{CategoryLists, CategoryVar};
pub use cms_content::Post;
pub use date_var::{DateArchive, DateFlags, DateParts, StampVar, TimeParts, WeekVar};
pub use error::Error;
pub use field_var::FieldVar;
pub use found_rows::FoundRows;
pub use front::{Front, FrontOptions, FrontPages};
pub use home::Home;
pub use load::Query;
pub use menu_var::MenuVar;
pub use name_var::NameVar;
pub use not_found::{ErrorVar, NotFound, NotFoundFlags};
pub use page_limit::PageLimit;
pub use page_name_var::PageNameVar;
pub use page_var::PageVar;
pub use parent_ids::ParentIds;
pub use post_ids::PostIds;
pub use post_names::PostNames;
pub use post_var::PostVar;
pub use preview_var::PreviewVar;
pub use probe_var::{Probe, ProbeVar};
pub use rest::RestMain;
pub use search_var::SearchVar;
pub use singular::Singular;
pub use status_var::StatusVar;
pub use tag_var::{TagLists, TagSlugLists, TagVar};
pub use tax_var::{RegisteredTax, Tax, TaxClause, TaxNode, TaxVar};
pub use title_var::TitleVar;
pub use type_var::{TypeArchive, TypeVar};
pub use view_var::ViewVar;
