// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Record visibility and preserved inventory links.

use super::Upgrade;
use crate::profiles::competition;

/// Record lifecycle migrations in version order.
pub(super) const STEPS: &[Upgrade] = &[
    Upgrade {
        name: "record archives",
        migration: include_str!("../../../../../migrations/051-record-archives.sql"),
        fixture: include_str!("../../../sql/inventory-v51-check.sql"),
        rollback_check: "SELECT version = 50
        AND to_regclass('depot.archive_change') IS NULL
        AND to_regclass('depot.archived_record') IS NULL
        AND to_regproc('depot.protect_server_history') IS NOT NULL
        FROM depot.schema_version;",
        after: Some(competition::stock::archive),
    },
    Upgrade {
        name: "duplicate comparison",
        migration: include_str!("../../../../../migrations/052-merge-preview.sql"),
        fixture: include_str!("../../../sql/inventory-v52-check.sql"),
        rollback_check: "SELECT version = 51
        AND to_regclass('depot.merge_input') IS NULL
        AND to_regproc('depot.review_article_merge') IS NULL
        FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "duplicate association",
        migration: include_str!("../../../../../migrations/053-article-merge.sql"),
        fixture: include_str!("../../../sql/inventory-v53-check.sql"),
        rollback_check: "SELECT version = 52
        AND to_regclass('depot.article_merge') IS NULL
        AND to_regclass('depot.readable_article') IS NULL
        AND to_regclass('depot.readable_merge') IS NULL
        AND to_regproc('depot.confirm_article_merge') IS NULL
        FROM depot.schema_version;",
        after: Some(competition::stock::merge_articles),
    },
    Upgrade {
        name: "individual merge choices",
        migration: include_str!("../../../../../migrations/054-merge-choices.sql"),
        fixture: include_str!("../../../sql/inventory-v54-check.sql"),
        rollback_check: "SELECT version = 53
        AND to_regtype('depot.merge_choice') IS NULL
        AND to_regproc('depot.propose_article_merge') IS NULL
        FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "article identity history",
        migration: include_str!("../../../../../migrations/055-article-identity.sql"),
        fixture: include_str!("../../../sql/inventory-v55-check.sql"),
        rollback_check: "SELECT version = 54
        AND to_regclass('depot.article_identity_change') IS NULL
        AND to_regproc('depot.apply_article_identity') IS NULL
        AND to_regproc('depot.guard_article_identity') IS NULL
        AND NOT EXISTS (SELECT FROM pg_attribute WHERE attname = 'identity_revision'
                         AND attrelid IN ('depot.article'::regclass, 'depot.merge_input'::regclass))
        FROM depot.schema_version;",
        after: Some(competition::stock::change_identity),
    },
    Upgrade {
        name: "undo article associations",
        migration: include_str!("../../../../../migrations/056-undo-association.sql"),
        fixture: include_str!("../../../sql/inventory-v56-check.sql"),
        rollback_check: "SELECT version = 55
        AND to_regclass('depot.active_article_merge') IS NULL
        AND to_regproc('depot.undo_article_merge') IS NULL
        AND to_regproc('depot.lock_article_pair') IS NULL
        AND to_regproc('depot.guard_merge_revision') IS NULL
        AND depot.merge_destination(3, 10, 3) = 4
        FROM depot.schema_version;",
        after: Some(competition::stock::undo_merge),
    },
    Upgrade {
        name: "article history lock order",
        migration: include_str!("../../../../../migrations/057-article-locks.sql"),
        fixture: include_str!("../../../sql/inventory-v57-check.sql"),
        rollback_check: "SELECT version = 56
        AND to_regproc('depot.lock_tag_article') IS NOT NULL
        AND to_regproc('depot.lock_change_article') IS NULL
        FROM depot.schema_version;",
        after: Some(competition::stock::article_order),
    },
    Upgrade {
        name: "adopt reviewed article choices",
        migration: include_str!("../../../../../migrations/058-adopt-choices.sql"),
        fixture: include_str!("../../../sql/inventory-v58-check.sql"),
        rollback_check: "SELECT version = 57
        AND to_regproc('depot.guard_category_change') IS NULL
        AND to_regproc('depot.confirm_resolved_merge') IS NULL
        AND to_regproc('depot.record_merge_outcome') IS NULL
        AND to_regproc('depot.merge_conflicts') IS NULL
        AND to_regtype('depot.merge_part') IS NULL
        AND to_regproc('depot.merge_reversal') IS NULL
        AND NOT EXISTS (SELECT FROM pg_attribute WHERE attname = 'decisions'
                         AND attrelid = 'depot.article_merge'::regclass)
        AND depot.merge_destination(3, 10, 5) = 6
        FROM depot.schema_version;",
        after: Some(competition::stock::adopt),
    },
    Upgrade {
        name: "individual pieces from stock",
        migration: include_str!("../../../../../migrations/059-individual-pieces.sql"),
        fixture: include_str!("../../../sql/inventory-v59-check.sql"),
        rollback_check: "SELECT version = 58
        AND to_regproc('depot.reserve_piece') IS NULL
        AND to_regproc('depot.withdraw_piece') IS NULL
        AND to_regproc('depot.check_separate_purchase') IS NULL
        AND NOT EXISTS (SELECT FROM pg_attribute WHERE attname IN
            ('source_lot', 'lot_revision', 'acquisition_id')
            AND attrelid = 'depot.object_change'::regclass)
        AND (SELECT digits FROM depot.stock_lot WHERE inventory_id = 2 AND lot_id = 7) = 1
        FROM depot.schema_version;",
        after: Some(competition::lots::last_piece),
    },
    Upgrade {
        name: "local administrator setup",
        migration: include_str!("../../../../../migrations/060-local-setup.sql"),
        fixture: include_str!("../../../sql/inventory-v60-check.sql"),
        rollback_check: "SELECT version = 59
        AND to_regclass('depot.setup_proof') IS NULL
        AND to_regproc('depot.setup_window') IS NULL
        AND to_regproc('depot.lock_setup') IS NULL
        AND to_regproc('depot.issue_setup') IS NULL
        AND to_regproc('depot.revoke_setup') IS NULL
        AND to_regproc('depot.finish_setup') IS NULL
        AND to_regproc('depot.require_setup') IS NULL
        AND (SELECT revision FROM depot.server_head) = 3
        FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "confirmed address reservations",
        migration: include_str!("../../../../../migrations/061-confirmed-address.sql"),
        fixture: include_str!("../../../sql/inventory-v61-check.sql"),
        rollback_check: "SELECT version = 60
        AND to_regproc('depot.confirm_address') IS NULL
        AND to_regproc('depot.guard_address') IS NULL
        AND NOT EXISTS (SELECT FROM pg_attribute WHERE attname IN
            ('verified_address', 'address_revision')
            AND attrelid = 'depot.local_account'::regclass)
        FROM depot.schema_version;",
        after: Some(competition::access::addresses),
    },
    Upgrade {
        name: "private invitations",
        migration: include_str!("../../../../../migrations/062-invitations.sql"),
        fixture: include_str!("../../../sql/inventory-v62-check.sql"),
        rollback_check: "SELECT version = 61
        AND to_regclass('depot.invitation') IS NULL
        AND to_regproc('depot.invitation_window') IS NULL
        AND to_regproc('depot.lock_invitation') IS NULL
        AND to_regproc('depot.invite_member') IS NULL
        AND to_regproc('depot.accept_invitation') IS NULL
        AND to_regproc('depot.revoke_invitation') IS NULL
        AND to_regproc('depot.end_account_invitations') IS NULL
        AND to_regproc('depot.end_owner_invitations') IS NULL
        FROM depot.schema_version;",
        after: Some(competition::access::invitation),
    },
    Upgrade {
        name: "registration by invitation",
        migration: include_str!("../../../../../migrations/063-invited-registration.sql"),
        fixture: include_str!("../../../sql/inventory-v63-check.sql"),
        rollback_check: "SELECT version = 62
        AND to_regclass('depot.one_registration') IS NULL
        AND to_regproc('depot.lock_address') IS NULL
        AND to_regproc('depot.require_unclaimed') IS NULL
        AND to_regproc('depot.end_registration') IS NULL
        AND to_regproc('depot.require_inviter') IS NULL
        AND to_regproc('depot.consume_invitation') IS NULL
        AND to_regproc('depot.invite_address') IS NULL
        AND to_regproc('depot.register_invited') IS NULL
        AND (SELECT count(*) FROM pg_attribute WHERE attname IN
            ('recipient_id', 'address_revision') AND attnotnull
            AND attrelid = 'depot.invitation'::regclass) = 2
        FROM depot.schema_version;",
        after: Some(competition::access::registration),
    },
    Upgrade {
        name: "inventory number reversal",
        migration: include_str!("../../../../../migrations/064-undo-renumbering.sql"),
        fixture: include_str!("../../../sql/inventory-v64-check.sql"),
        rollback_check: "SELECT version = 63
        AND to_regproc('depot.lock_renumbering') IS NULL
        AND to_regproc('depot.undo_renumbering') IS NULL
        FROM depot.schema_version;",
        after: Some(competition::numbers::reversal),
    },
    Upgrade {
        name: "warranty reminder calendar",
        migration: include_str!("../../../../../migrations/065-warranty-reminders.sql"),
        fixture: include_str!("../../../sql/inventory-v65-check.sql"),
        rollback_check: "SELECT version = 64
        AND to_regproc('depot.warranty_reminders') IS NULL
        AND NOT EXISTS (SELECT FROM pg_trigger
            WHERE tgrelid = 'depot.warranty_change'::regclass
              AND tgname = 'protect_record_history')
        FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "warranty reversal",
        migration: include_str!("../../../../../migrations/066-undo-warranty.sql"),
        fixture: include_str!("../../../sql/inventory-v66-check.sql"),
        rollback_check: "SELECT version = 65
        AND to_regproc('depot.undo_warranty') IS NULL
        FROM depot.schema_version;",
        after: Some(competition::warranty::reversal),
    },
    Upgrade {
        name: "original object charge",
        migration: include_str!("../../../../../migrations/067-object-purchase.sql"),
        fixture: include_str!("../../../sql/inventory-v67-check.sql"),
        rollback_check: "SELECT version = 66
        AND to_regproc('depot.object_purchase') IS NULL
        FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "purchase history protection",
        migration: include_str!("../../../../../migrations/068-protect-purchase-history.sql"),
        fixture: include_str!("../../../sql/inventory-v68-check.sql"),
        rollback_check: "SELECT version = 67
        AND NOT EXISTS (SELECT FROM pg_trigger
            WHERE tgrelid IN ('depot.purchase_change'::regclass,
                              'depot.purchase_line_change'::regclass,
                              'depot.purchase_position'::regclass)
              AND tgname = 'protect_record_history')
        FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "local administrator registration",
        migration: include_str!("../../../../../migrations/069-register-administrator.sql"),
        fixture: include_str!("../../../sql/inventory-v69-check.sql"),
        rollback_check: "SELECT version = 68
        AND to_regproc('depot.register_administrator') IS NULL
        FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "session inventory selection",
        migration: include_str!("../../../../../migrations/070-session-inventories.sql"),
        fixture: super::SESSION_INVENTORIES,
        rollback_check: "SELECT version = 69
        AND to_regproc('depot.session_inventories') IS NULL
        FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "private searches by session",
        migration: include_str!("../../../../../migrations/071-session-searches.sql"),
        fixture: super::SESSION_SEARCHES,
        rollback_check: "SELECT version = 70
        AND to_regproc('depot.session_actor') IS NULL
        AND to_regproc('depot.session_searches') IS NULL
        AND to_regproc('depot.session_search_results') IS NULL
        FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "whole stock lots",
        migration: include_str!("../../../../../migrations/072-combine-lots.sql"),
        fixture: include_str!("../../../sql/inventory-v72-check.sql"),
        rollback_check: "SELECT version = 71
        AND to_regproc('depot.combine_lots') IS NULL
        FROM depot.schema_version;",
        after: Some(competition::lots::combine_lots),
    },
    Upgrade {
        name: "article lookup by session",
        migration: include_str!("../../../../../migrations/073-session-articles.sql"),
        fixture: super::SESSION_ARTICLES,
        rollback_check: "SELECT version = 72
        AND to_regproc('depot.session_articles') IS NULL
        FROM depot.schema_version;",
        after: None,
    },
];
