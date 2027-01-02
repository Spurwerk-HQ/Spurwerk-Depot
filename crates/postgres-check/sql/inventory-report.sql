BEGIN READ ONLY;
SELECT current_database()
 WHERE current_setting('listen_addresses') = '' AND inet_client_addr() IS NULL
   AND current_setting('transaction_read_only') = 'on'
   AND NOT pg_has_role(current_user, 'pg_read_all_settings', 'USAGE');
SELECT version FROM depot.schema_version;
SELECT account_id, active FROM depot.local_account ORDER BY account_id;
SELECT account_id, verified_address, address_revision FROM depot.local_account
 WHERE verified_address IS NOT NULL OR address_revision > 0 ORDER BY account_id;
SELECT inventory_id, kind, record_id, revision, actor_id, archived, origin
  FROM depot.archive_change ORDER BY inventory_id, kind, record_id, revision;
SELECT inventory_id, kind, record_id, revision
  FROM depot.archived_record ORDER BY inventory_id, kind, record_id;
SELECT count(*) FROM depot.search_articles(1, 10, item_number => 'D-12');
SELECT revision FROM depot.server_head;
SELECT revision, account_id, actor_id, granted FROM depot.server_change ORDER BY revision;
SELECT account_id, active FROM depot.server_role ORDER BY account_id;
SELECT (SELECT count(*) FROM depot.search_articles(1, 40)),
       (SELECT count(*) FROM depot.lot_overview(1, 40, 3)),
       (SELECT count(*) FROM depot.purchase_subtotals(1, 40));
SELECT a.account_id, c.inventory_id, c.display_name, c.member_role
  FROM depot.local_account a CROSS JOIN LATERAL depot.inventory_choices(a.account_id) c
 ORDER BY a.account_id, c.inventory_id;
SELECT i.inventory_id, i.lead_id, m.account_id, m.member_role
  FROM depot.inventory i JOIN depot.membership m USING (inventory_id)
 ORDER BY i.inventory_id, m.account_id;
SELECT inventory_id, article_id, designation, category, manufacturer_number, gtin
  FROM depot.article ORDER BY inventory_id, article_id;
SELECT inventory_id, object_id, revision, article_id, inventory_number
  FROM depot.physical_object ORDER BY inventory_id, object_id;
SELECT inventory_id, object_id, revision, article_id, inventory_number, actor_id,
       changed_at IS NOT NULL, origin
  FROM depot.object_change ORDER BY inventory_id, object_id, revision;
SELECT inventory_id, object_id, source_lot, lot_revision, acquisition_id
  FROM depot.object_change WHERE source_lot IS NOT NULL
 ORDER BY inventory_id, object_id;
SELECT inventory_id, lot_id, revision, article_id, unit, places, digits
  FROM depot.stock_lot ORDER BY inventory_id, lot_id;
SELECT inventory_id, lot_id, acquisition_id, digits FROM depot.lot_share
 ORDER BY inventory_id, lot_id, acquisition_id;
SELECT inventory_id, change_id, article_id, acquisition_id, lot_id, revision, unit, places,
       digits, actor_id, source_id, source_revision, origin
  FROM depot.lot_change ORDER BY inventory_id, change_id;
SELECT inventory_id, purchase_id, revision, actor_id,
       dealer, reference, receipt_ref, bought_year, bought_month, bought_day, currency,
       shipping, discount, origin FROM depot.purchase_change
 ORDER BY inventory_id, purchase_id, revision;
SELECT inventory_id, place_id, short_number FROM depot.storage_place
 ORDER BY inventory_id, place_id;
SELECT inventory_id, lot_id, place_id, digits FROM depot.placement
 ORDER BY inventory_id, lot_id, place_id;
SELECT inventory_id, lot_id, revision, actor_id, source_id, destination_id,
       digits, reason, origin
  FROM depot.placement_change ORDER BY inventory_id, lot_id, revision;
SELECT inventory_id, line_id, revision, actor_id, purchase_id, header_revision,
       quantity, unit, price, origin
  FROM depot.purchase_line_change ORDER BY inventory_id, line_id, revision;
SELECT inventory_id, position_id, actor_id, line_id, object_id, acquisition_id, origin
  FROM depot.purchase_position ORDER BY inventory_id, position_id;
SELECT c.relname, t.tgenabled, t.tgtype = guard.tgtype
  FROM pg_trigger t JOIN pg_class c ON c.oid = t.tgrelid
  JOIN pg_trigger guard ON guard.tgrelid = 'depot.warranty_change'::regclass
                       AND guard.tgname = t.tgname
 WHERE c.relnamespace = 'depot'::regnamespace
   AND c.relname IN ('purchase_change', 'purchase_line_change', 'purchase_position')
   AND t.tgname = 'protect_record_history'
   AND t.tgfoid = 'depot.protect_record_history()'::regprocedure
 ORDER BY c.relname COLLATE "C";
SELECT target.object_id, p.purchase_id, p.line_id, p.position_id, p.currency, p.price
  FROM (VALUES (1, 10, 7), (1, 10, 8), (2, 20, 7), (2, 20, 8)) target(scope, actor, object_id)
 CROSS JOIN LATERAL depot.object_purchase(target.scope, target.actor, target.object_id) p
 ORDER BY target.scope, target.object_id;
SELECT inventory_id, purchase_id, currency, sum(price), count(*) - count(price)
  FROM depot.current_line_price
 GROUP BY inventory_id, purchase_id, currency
 ORDER BY inventory_id, purchase_id, currency;
SELECT i.inventory_id, t.currency, t.known_total, t.unpriced
  FROM depot.inventory i
 CROSS JOIN LATERAL depot.purchase_subtotals(i.inventory_id, i.lead_id) t
 ORDER BY i.inventory_id, t.currency;
SELECT count(*) FROM depot.purchase_subtotals(1, 20);
SELECT count(*) FROM depot.purchase_subtotals(1, 30);
SELECT inventory_id, warranty_id, revision, actor_id, kind, provider, object_id,
       purchase_id, acquisition_id, extends_id, starts, ends, terms, evidence_ref, reminder, origin
  FROM depot.warranty_change ORDER BY inventory_id, warranty_id, revision;
SELECT warranty_id, revision, reminder
  FROM depot.warranty_reminders(1, 10, '2026-01-01', '2028-01-31')
 ORDER BY reminder, warranty_id;
SELECT inventory_id, article_id, revision, actor_id, manufacturer, model_number,
       nominal_size, scale_model, scale_original, gauge_um, source_ref, notes, origin
  FROM depot.article_detail ORDER BY inventory_id, article_id, revision;
SELECT a.inventory_id, a.article_id, a.designation, d.model_number, d.gauge_um
  FROM depot.article a LEFT JOIN depot.current_article_detail d USING (inventory_id, article_id)
 ORDER BY a.inventory_id, a.article_id;
SELECT i.inventory_id, array_agg(d.article_id ORDER BY d.article_id)
                         FILTER (WHERE d.article_id IS NOT NULL)
  FROM depot.inventory i
  LEFT JOIN depot.current_article_detail d
    ON d.inventory_id = i.inventory_id
   AND d.scale_original = 87 * d.scale_model AND d.gauge_um = 16500
 GROUP BY i.inventory_id ORDER BY i.inventory_id;
SELECT inventory_id, object_id, revision, actor_id, serial_number, running_number,
       condition_note, ownership_note, notes, origin
  FROM depot.object_detail ORDER BY inventory_id, object_id, revision;
SELECT p.inventory_id, p.inventory_number, d.serial_number, d.running_number
  FROM depot.physical_object p
  JOIN depot.current_object_detail d USING (inventory_id, object_id)
 WHERE p.inventory_id = 1 AND d.running_number = '001 234-5'
 ORDER BY p.inventory_id, p.object_id;
SELECT p.inventory_id, p.object_id, d.revision, d.serial_number, d.running_number,
       d.condition_note, d.ownership_note, d.notes
  FROM depot.physical_object p
  LEFT JOIN depot.current_object_detail d USING (inventory_id, object_id)
 ORDER BY p.inventory_id, p.object_id;
SELECT inventory_id, fitment_revision FROM depot.inventory ORDER BY inventory_id;
SELECT inventory_id, component_id, revision, actor_id, host_id, slot, origin
  FROM depot.fitment_change ORDER BY inventory_id, component_id, revision;
SELECT inventory_id, component_id, revision, host_id, slot
  FROM depot.fitment_state ORDER BY inventory_id, component_id;
SELECT inventory_id, array_agg(object_id ORDER BY object_id)
  FROM depot.unfitted_object GROUP BY inventory_id ORDER BY inventory_id;
SELECT array_agg(article_id ORDER BY ordinality)
  FROM depot.search_articles(1, 10, direction => 'descending') WITH ORDINALITY;
SELECT inventory_id, actor_id, search_id, revision, display_name, archived, direction,
       description, maker, product_number, barcode, model, size_name, model_part,
       original_part, track_gauge_um, item_number, serial, running, required_tags, origin
  FROM depot.saved_search ORDER BY inventory_id, actor_id, search_id, revision;
SELECT search_id, display_name FROM depot.private_searches(1, 10) ORDER BY search_id;
SELECT array_agg(article_id ORDER BY ordinality)
  FROM depot.run_saved_search(1, 10, 2, 2) WITH ORDINALITY;
SELECT count(*) FROM depot.run_saved_search(1, 10, 1, 1);
SELECT count(*) FROM depot.private_searches(1, 40);
SELECT count(*) FROM depot.run_saved_search(1, 40, 1, 1);
SELECT article_id FROM depot.run_saved_search(2, 20, 1, 2);
SELECT inventory_id, member_id, revision, actor_id, granted, origin
  FROM depot.definition_grant_change ORDER BY inventory_id, member_id, revision;
SELECT inventory_id, member_id, revision FROM depot.definition_grant ORDER BY inventory_id, member_id;
SELECT inventory_id, account_id FROM depot.field_designer ORDER BY inventory_id, account_id;
SELECT inventory_id, member_id, revision, actor_id, granted, article_id, object_id, field, origin
  FROM depot.search_grant_change ORDER BY inventory_id, member_id, revision;
SELECT inventory_id, member_id, revision, article_id, object_id, field
  FROM depot.active_search_grant ORDER BY inventory_id, member_id, revision;
SELECT article_id, designation, category, manufacturer_number, gtin, manufacturer, model_number
  FROM depot.search_articles(1, 20, serial => '007');
SELECT count(*) FROM depot.search_articles(1, 20, serial => '0007');
SELECT article_id, designation FROM depot.search_articles(1, 30, required_tags => ARRAY['Track']);
SELECT search_id, revision, display_name FROM depot.private_searches(1, 20);
SELECT article_id, designation FROM depot.run_saved_search(1, 20, 1, 2);
SELECT article_id, designation FROM depot.run_saved_search(1, 30, 1, 1);
SELECT inventory_id, field_id, revision, actor_id, target, kind, label, unit,
       position, searchable, archived, exchange_enabled, origin
  FROM depot.field_definition ORDER BY inventory_id, field_id, revision;
SELECT inventory_id, field_id, revision FROM depot.field_head ORDER BY inventory_id, field_id;
SELECT inventory_id, field_id, revision, label FROM depot.current_field
 ORDER BY inventory_id, field_id;
SELECT inventory_id, field_id, record_id, revision, definition_revision, actor_id,
       article_id, object_id, text_value, number_value, truth_value, date_value,
       cost, currency, cleared, origin
  FROM depot.record_value ORDER BY inventory_id, field_id, record_id, revision;
SELECT field_id, label, definition_revision, current_revision, article_id, object_id,
       text_value, number_value, unit, truth_value, date_value, cost, currency
  FROM depot.record_values(1, 10) ORDER BY field_id, article_id, object_id;
SELECT count(*) FROM depot.record_values(1, 30);
SELECT count(*) FROM depot.record_values(2, 20);
SELECT field_id, article_id, revision, label, text_value
  FROM depot.record_values(2, 20) WHERE field_id = 9 ORDER BY article_id;
SELECT inventory_id, field_id, revision, proposed_number, proposed_text, proposed_truth,
       proposed_date, proposed_cost, proposed_currency FROM depot.field_definition
 WHERE num_nonnulls(proposed_number, proposed_text, proposed_truth, proposed_date,
                    proposed_cost, proposed_currency) > 0
 ORDER BY inventory_id, field_id, revision;
SELECT field_id, revision, unit, proposed_number
  FROM depot.creation_defaults(1, 10, 'object', 100) ORDER BY field_id;
SELECT count(*) FROM depot.creation_defaults(1, 10, 'object', 9);
SELECT count(*) FROM depot.creation_defaults(1, 30, 'object', 100);
SELECT inventory_id, field_id, revision, number_bounds
  FROM depot.field_definition WHERE number_bounds IS NOT NULL
 ORDER BY inventory_id, field_id, revision;
SELECT d.inventory_id, d.field_id, d.revision, t.language, t.label
  FROM depot.field_definition d CROSS JOIN LATERAL unnest(d.translations) t
 ORDER BY d.inventory_id, d.field_id, d.revision, t.language::text COLLATE "C";
SELECT field_id, revision, label FROM depot.field_labels(1, 10, 'de-DE') WHERE field_id = 2;
SELECT field_id, revision, label FROM depot.field_labels(1, 10, 'en-GB') WHERE field_id = 2;
SELECT count(*) FROM depot.field_labels(1, 30, 'de-DE');
SELECT inventory_id, article_id, revision, actor_id, previous_category, category, origin
  FROM depot.category_change ORDER BY inventory_id, article_id, revision;
SELECT inventory_id, article_id, category_revision, category
  FROM depot.article WHERE category_revision IS NOT NULL ORDER BY inventory_id, article_id;
SELECT inventory_id, field_id, revision, template_category
  FROM depot.field_definition WHERE target = 'category'
 ORDER BY inventory_id, field_id, revision;
SELECT field_id, revision, label, category_revision
  FROM depot.article_templates(2, 20, 1, 'en-GB') ORDER BY field_id;
SELECT field_id, revision, label, category_revision
  FROM depot.article_templates(1, 10, 3, 'de-DE') ORDER BY field_id;
SELECT count(*) FROM depot.article_templates(1, 30, 3, 'de-DE');
SELECT inventory_id, field_id, article_id, revision, category_revision
  FROM depot.record_value WHERE category_revision IS NOT NULL
 ORDER BY inventory_id, field_id, article_id, revision;
SELECT d.inventory_id, d.field_id, d.revision, o.option_id, o.label, o.archived
  FROM depot.field_definition d CROSS JOIN LATERAL unnest(d.options) WITH ORDINALITY o
 ORDER BY d.inventory_id, d.field_id, d.revision, o.ordinality;
SELECT revision, option_id, label, archived
  FROM depot.field_options(1, 10, 10) WITH ORDINALITY ORDER BY ordinality;
SELECT revision, option_id, label, archived
  FROM depot.field_options(2, 20, 10) WITH ORDINALITY ORDER BY ordinality;
SELECT inventory_id, field_id, record_id, revision, option_ids FROM depot.record_value
 WHERE option_ids IS NOT NULL ORDER BY inventory_id, field_id, record_id, revision;
SELECT field_id, article_id, object_id, revision, definition_revision, option_id, label, archived
  FROM depot.selected_options(1, 10) WITH ORDINALITY ORDER BY ordinality;
SELECT field_id, article_id, object_id, revision, definition_revision, option_id, label, archived
  FROM depot.selected_options(2, 20) WITH ORDINALITY ORDER BY ordinality;
SELECT inventory_id, field_id, revision, proposed_options FROM depot.field_definition
 WHERE proposed_options IS NOT NULL ORDER BY inventory_id, field_id, revision;
SELECT field_id, revision, option_id, option_label
  FROM depot.creation_choices(1, 10, 'object', 100) WITH ORDINALITY ORDER BY ordinality;
SELECT inventory_id, object_id, object_revision, actor_id, origin
  FROM depot.component_designation ORDER BY inventory_id, object_id;
SELECT component_id FROM depot.components(1, 10) ORDER BY component_id;
SELECT count(*) FROM depot.record_values(1, 20) WHERE field_id = 12;
SELECT inventory_id, field_id, record_id, revision, place_id, purchase_id, purchase_revision
  FROM depot.record_value WHERE place_id IS NOT NULL OR purchase_id IS NOT NULL
 ORDER BY inventory_id, field_id, record_id, revision;
SELECT field_id, revision, text_value FROM depot.place_values(1, 10, 1);
SELECT field_id, revision, text_value FROM depot.purchase_values(1, 10, 1);
SELECT inventory_id, field_id, revision, reference_kind
  FROM depot.field_definition WHERE kind = 'reference'
 ORDER BY inventory_id, field_id, revision;
SELECT field_id, revision, label, reference_kind
  FROM depot.reference_fields(1, 10, 'en-GB') ORDER BY field_id;
SELECT field_id, revision, source_kind, source_id, reference_kind, destination, linked_header
  FROM depot.record_references(1, 10) ORDER BY field_id, source_id;
SELECT revision, linked_lot FROM depot.record_value
 WHERE inventory_id = 1 AND field_id = 17 AND article_id = 1 ORDER BY revision;
SELECT t.kind, d.field_id, d.revision, d.proposed_text, c.field_id, c.option_id
  FROM (VALUES ('component'::depot.field_target), ('location'), ('purchase')) t(kind)
 CROSS JOIN LATERAL depot.creation_defaults(1, 10, t.kind, 100) d
 CROSS JOIN LATERAL depot.creation_choices(1, 10, t.kind, 100) c
 ORDER BY d.field_id, c.field_id;
SELECT field_id, revision, proposed_text, proposed_options
  FROM depot.category_proposals(1, 10, 100, 'track') ORDER BY field_id;
SELECT count(*) FROM depot.category_proposals(1, 10, 3, 'track');
SELECT count(*) FROM depot.duplicate_candidates(1, 10, 1);
SELECT count(*) FROM depot.duplicate_candidates(2, 20, 1);
SELECT article_id, gtin_match, product_match FROM depot.duplicate_candidates(3, 10, 1);
SELECT (original).article_id, (destination).article_id, additions, conflicts
  FROM depot.review_article_merge(3, 10, 1, 2);
SELECT article_id, revision, previous_tags, proposed_tags
  FROM depot.preview_tags(1, 10, ARRAY[3, 1, 2], 'add', 'Track') WITH ORDINALITY
 ORDER BY ordinality;
SELECT article_id, revision, previous_tags, proposed_tags
  FROM depot.preview_tags(3, 10, ARRAY[2, 1], 'remove', 'West') WITH ORDINALITY
 ORDER BY ordinality;
SELECT inventory_id, article_id, revision, tags
  FROM depot.current_article_tags WHERE inventory_id = 3 ORDER BY article_id;
SELECT record_id, article_id
  FROM depot.measurement_matches(1, 10, 1, 'mm', '[12.5,12.75]') WITH ORDINALITY
 ORDER BY ordinality;
SELECT inventory_id, kind, object_id, revision, actor_id, group_id, slot, origin
  FROM depot.group_change ORDER BY inventory_id, kind, object_id, revision;
SELECT inventory_id, kind, group_id, slot, object_id, revision
  FROM depot.object_group ORDER BY inventory_id, kind, group_id, slot, object_id;
SELECT inventory_id, article_id, revision, actor_id, tags, origin
  FROM depot.article_tags ORDER BY inventory_id, article_id, revision;
SELECT inventory_id, article_id FROM depot.search_articles(1, 10, required_tags => ARRAY['Set A'])
 ORDER BY article_id;
SELECT count(*) FROM depot.search_articles(1, 20, required_tags => ARRAY['Set A']);
SELECT inventory_id, article_id, designation, manufacturer_number, gtin, manufacturer, model_number
  FROM depot.search_articles(1, 10, product_number => '000-A', barcode => '00120340')
 ORDER BY article_id;
SELECT inventory_id, article_id, designation FROM depot.search_articles(1, 10, model_part => 1,
    original_part => 87, track_gauge_um => 16500) ORDER BY article_id;
SELECT count(*) FROM depot.search_articles(1, 20);
SELECT b.inventory_id, b.article_id, b.lot_id, b.revision, b.unit, b.places,
       b.total_digits, b.unassigned_digits, b.place_id, b.short_number, b.placed_digits
  FROM depot.search_articles(1, 10) a
 CROSS JOIN LATERAL depot.lot_overview(a.inventory_id, 10, a.article_id) b
 ORDER BY b.article_id, b.lot_id, b.place_id NULLS FIRST;
SELECT count(*) FROM depot.lot_overview(1, 30, 3);
PREPARE required_tags(bigint, bigint, text, text, text) AS
SELECT count(*), min(article_id) FROM depot.search_articles(
    $1, $2, model => $3, track_gauge_um => 16500, required_tags => ARRAY[$4, $5]);
EXECUTE required_tags(1, 10, '007', 'Track', 'Yard');
EXECUTE required_tags(1, 10, '007', 'Historic', 'Yard');
EXECUTE required_tags(1, 10, '007', 'Track', 'Historic');
EXECUTE required_tags(1, 20, '007', 'Track', 'Yard');
DEALLOCATE required_tags;
SELECT inventory_id, original_id, destination_id, actor_id, revision, origin, linked
  FROM depot.article_merge ORDER BY inventory_id, original_id, revision;
SELECT depot.merge_destination(3, 10, 5),
       (SELECT article_id FROM depot.search_articles(3, 10, item_number => '0081')),
       depot.merge_destination(3, 20, 5) IS NULL,
       NOT EXISTS (SELECT FROM depot.search_articles(3, 20, item_number => '0081'));
SELECT depot.merge_destination(3, 10, 3) IS NULL;
SELECT article_id FROM depot.search_articles(3, 10, item_number => '0080');
SELECT depot.merge_destination(3, 20, 3) IS NULL,
       (SELECT article_id FROM depot.search_articles(3, 20, item_number => '0080')),
       NOT EXISTS (SELECT FROM depot.searchable_article
                    WHERE inventory_id = 3 AND account_id = 20 AND article_id = 4);
SELECT designation, tags FROM depot.propose_article_merge(
    3, 10, depot.review_article_merge(3, 10, 1, 2),
    ARRAY[('tags', 'original'), ('designation', 'destination')]::depot.merge_choice[]
);
SELECT h.inventory_id, h.article_id, h.revision, h.actor_id, h.previous_designation,
       h.previous_number, h.previous_gtin, h.designation, h.manufacturer_number, h.gtin,
       h.origin, a.identity_revision
  FROM depot.article_identity_change h JOIN depot.article a USING (inventory_id, article_id)
 ORDER BY h.inventory_id, h.article_id, h.revision;
SELECT h.inventory_id, h.original_id, h.revision, c.field, c.side, h.identity_edit,
       h.category_edit, h.detail_edit, h.tag_edit, h.source_identity, h.source_category,
       h.source_detail, h.source_tags, h.link_count
  FROM depot.article_merge h LEFT JOIN LATERAL unnest(h.decisions) c ON true
 WHERE h.identity_edit IS NOT NULL OR h.category_edit IS NOT NULL OR h.detail_edit IS NOT NULL
    OR h.tag_edit IS NOT NULL OR cardinality(h.decisions) > 0
 ORDER BY h.inventory_id, h.original_id, h.revision, c.field;
SELECT depot.merge_destination(3, 10, 9), designation, category, model_number
  FROM depot.merge_reversal(3, 10, 9, 10, 1);
COMMIT;
