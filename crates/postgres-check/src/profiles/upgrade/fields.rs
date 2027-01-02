// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Custom fields and article categories.

use super::Upgrade;
use crate::profiles::competition;

/// Field and category migrations in version order.
pub(super) const STEPS: &[Upgrade] = &[
    Upgrade {
        name: "field definitions",
        migration: include_str!("../../../../../migrations/025-field-definitions.sql"),
        fixture: include_str!("../../../sql/inventory-v25-check.sql"),
        rollback_check: "SELECT version = 24
            AND to_regclass('depot.field_definition') IS NULL
            AND to_regclass('depot.field_head') IS NULL
            AND to_regclass('depot.current_field') IS NULL
            AND to_regtype('depot.field_target') IS NULL
            AND to_regtype('depot.field_kind') IS NULL
            AND to_regproc('depot.require_field_designer') IS NULL
            AND to_regproc('depot.apply_field_definition') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::fields::field_definition),
    },
    Upgrade {
        name: "record values",
        migration: include_str!("../../../../../migrations/026-record-values.sql"),
        fixture: include_str!("../../../sql/inventory-v26-check.sql"),
        rollback_check: "SELECT version = 25
            AND to_regclass('depot.record_value') IS NULL
            AND to_regtype('depot.field_truth') IS NULL
            AND to_regproc('depot.valid_charge') IS NULL
            AND to_regproc('depot.check_record_value') IS NULL
            AND to_regproc('depot.record_values') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::fields::record_value),
    },
    Upgrade {
        name: "charge precision",
        migration: include_str!("../../../../../migrations/027-charge-precision.sql"),
        fixture: include_str!("../../../sql/inventory-v27-check.sql"),
        rollback_check: "SELECT version = 26
            AND (SELECT count(*) FROM pg_catalog.pg_constraint
                WHERE conrelid = 'depot.purchase_change'::regclass
                  AND conname IN ('purchase_change_check2', 'purchase_change_check3')) = 2
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_constraint
                WHERE conrelid = 'depot.purchase_change'::regclass
                  AND conname = 'valid_purchase_charges')
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "creation defaults",
        migration: include_str!("../../../../../migrations/028-creation-defaults.sql"),
        fixture: include_str!("../../../sql/inventory-v28-check.sql"),
        rollback_check: "SELECT version = 27
            AND to_regproc('depot.creation_defaults') IS NULL
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_attribute
                WHERE attrelid = 'depot.field_definition'::regclass
                  AND attname LIKE 'proposed%')
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "measurement bounds",
        migration: include_str!("../../../../../migrations/029-measurement-bounds.sql"),
        fixture: include_str!("../../../sql/inventory-v29-check.sql"),
        rollback_check: "SELECT version = 28
            AND to_regproc('depot.check_measurement_bounds') IS NULL
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_attribute
                WHERE attrelid = 'depot.field_definition'::regclass
                  AND attname = 'number_bounds')
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "field translations",
        migration: include_str!("../../../../../migrations/030-field-translations.sql"),
        fixture: include_str!("../../../sql/inventory-v30-check.sql"),
        rollback_check: "SELECT version = 29
            AND to_regtype('depot.field_language') IS NULL
            AND to_regtype('depot.field_translation') IS NULL
            AND to_regproc('depot.valid_translations') IS NULL
            AND to_regproc('depot.field_labels') IS NULL
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_attribute
                WHERE attrelid = 'depot.field_definition'::regclass
                  AND attname = 'translations')
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "category history",
        migration: include_str!("../../../../../migrations/031-category-history.sql"),
        fixture: include_str!("../../../sql/inventory-v31-check.sql"),
        rollback_check: "SELECT version = 30
            AND to_regclass('depot.category_change') IS NULL
            AND to_regproc('depot.apply_category_change') IS NULL
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_attribute
                WHERE attrelid = 'depot.article'::regclass
                  AND attname = 'category_revision')
            FROM depot.schema_version;",
        after: Some(competition::fields::category),
    },
    Upgrade {
        name: "category templates",
        migration: include_str!("../../../../../migrations/032-category-templates.sql"),
        fixture: include_str!("../../../sql/inventory-v32-check.sql"),
        rollback_check: "SELECT version = 31
            AND to_regproc('depot.check_template_category') IS NULL
            AND to_regproc('depot.article_templates') IS NULL
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_attribute
                WHERE attrelid = 'depot.field_definition'::regclass
                  AND attname = 'template_category')
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "per-article template values",
        migration: include_str!("../../../../../migrations/033-template-values.sql"),
        fixture: include_str!("../../../sql/inventory-v33-check.sql"),
        rollback_check: "SELECT version = 32
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_attribute
                WHERE attrelid = 'depot.record_value'::regclass
                  AND attname = 'category_revision')
            FROM depot.schema_version;",
        after: Some(competition::fields::template_value),
    },
    Upgrade {
        name: "field options",
        migration: include_str!("../../../../../migrations/034-field-options.sql"),
        fixture: include_str!("../../../sql/inventory-v34-check.sql"),
        rollback_check: "SELECT version = 33
            AND to_regtype('depot.field_option') IS NULL
            AND to_regproc('depot.check_field_options') IS NULL
            AND to_regproc('depot.field_options') IS NULL
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_attribute
                WHERE attrelid = 'depot.field_definition'::regclass
                  AND attname = 'options')
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "record selections",
        migration: include_str!("../../../../../migrations/035-record-options.sql"),
        fixture: include_str!("../../../sql/inventory-v35-check.sql"),
        rollback_check: "SELECT version = 34
            AND to_regproc('depot.selected_options') IS NULL
            AND to_regproc('depot.valid_selection') IS NULL
            AND to_regproc('depot.latest_record_values') IS NULL
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_attribute
                WHERE attrelid = 'depot.record_value'::regclass
                  AND attname = 'option_ids')
            FROM depot.schema_version;",
        after: Some(competition::fields::record_selection),
    },
    Upgrade {
        name: "option defaults",
        migration: include_str!("../../../../../migrations/036-option-defaults.sql"),
        fixture: include_str!("../../../sql/inventory-v36-check.sql"),
        rollback_check: "SELECT version = 35
            AND to_regproc('depot.creation_choices') IS NULL
            AND to_regproc('depot.creation_fields') IS NULL
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_attribute
                WHERE attrelid = 'depot.field_definition'::regclass
                  AND attname = 'proposed_options')
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "component designation",
        migration: include_str!("../../../../../migrations/037-component-designation.sql"),
        fixture: include_str!("../../../sql/inventory-v37-check.sql"),
        rollback_check: "SELECT version = 36
            AND to_regclass('depot.component_designation') IS NULL
            AND to_regproc('depot.check_component_revision') IS NULL
            AND to_regproc('depot.components') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::stock::designate_component),
    },
    Upgrade {
        name: "component values",
        migration: include_str!("../../../../../migrations/038-component-values.sql"),
        fixture: include_str!("../../../sql/inventory-v38-check.sql"),
        rollback_check: "SELECT version = 37
            AND to_regproc('depot.matches_record_target') IS NULL
            FROM depot.schema_version;",
        after: Some(competition::fields::component_value),
    },
    Upgrade {
        name: "place and purchase values",
        migration: include_str!("../../../../../migrations/039-place-purchase-values.sql"),
        fixture: include_str!("../../../sql/inventory-v39-check.sql"),
        rollback_check: "SELECT version = 38
            AND to_regproc('depot.place_values') IS NULL
            AND to_regproc('depot.purchase_values') IS NULL
            AND to_regproc('depot.current_record_values') IS NULL
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_attribute
                WHERE attrelid = 'depot.record_value'::regclass
                  AND attname IN ('place_id', 'purchase_id', 'purchase_revision'))
            FROM depot.schema_version;",
        after: Some(competition::fields::place_value),
    },
    Upgrade {
        name: "reference destinations",
        migration: include_str!("../../../../../migrations/040-reference-kinds.sql"),
        fixture: include_str!("../../../sql/inventory-v40-check.sql"),
        rollback_check: "SELECT version = 39
            AND to_regtype('depot.reference_kind') IS NULL
            AND to_regproc('depot.reference_fields') IS NULL
            AND to_regproc('depot.check_reference_kind') IS NULL
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_attribute
                WHERE attrelid = 'depot.field_definition'::regclass
                  AND attname = 'reference_kind')
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "record references",
        migration: include_str!("../../../../../migrations/041-record-references.sql"),
        fixture: include_str!("../../../sql/inventory-v41-check.sql"),
        rollback_check: "SELECT version = 40
            AND to_regproc('depot.record_references') IS NULL
            AND to_regproc('depot.current_field_payloads') IS NULL
            AND to_regproc('depot.current_record_values') IS NOT NULL
            AND NOT EXISTS (SELECT FROM pg_catalog.pg_attribute
                WHERE attrelid = 'depot.record_value'::regclass
                  AND attname IN ('linked_article', 'linked_object', 'linked_place',
                                  'linked_purchase', 'linked_header', 'linked_lot'))
            FROM depot.schema_version;",
        after: Some(competition::fields::record_reference),
    },
    Upgrade {
        name: "creation targets",
        migration: include_str!("../../../../../migrations/042-creation-targets.sql"),
        fixture: include_str!("../../../sql/inventory-v42-check.sql"),
        rollback_check: "SELECT version = 41
            AND NOT EXISTS (SELECT FROM depot.creation_fields(1, 10, 'location', 100))
            FROM depot.schema_version;",
        after: None,
    },
    Upgrade {
        name: "category proposals",
        migration: include_str!("../../../../../migrations/043-category-proposals.sql"),
        fixture: include_str!("../../../sql/inventory-v43-check.sql"),
        rollback_check: "SELECT version = 42
            AND to_regproc('depot.category_proposals') IS NULL
            AND to_regproc('depot.eligible_creation_fields') IS NULL
            FROM depot.schema_version;",
        after: None,
    },
];
