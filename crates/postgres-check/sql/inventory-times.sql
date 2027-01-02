SELECT extract(epoch FROM changed_at)
  FROM depot.object_change ORDER BY inventory_id, object_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.server_change ORDER BY revision;
SELECT extract(epoch FROM changed_at) FROM depot.archive_change
 ORDER BY inventory_id, kind, record_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.lot_change ORDER BY inventory_id, change_id;
SELECT extract(epoch FROM changed_at) FROM depot.purchase_change
 ORDER BY inventory_id, purchase_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.placement_change
 ORDER BY inventory_id, lot_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.purchase_line_change
 ORDER BY inventory_id, line_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.purchase_position
 ORDER BY inventory_id, position_id;
SELECT extract(epoch FROM changed_at) FROM depot.warranty_change
 ORDER BY inventory_id, warranty_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.article_detail
 ORDER BY inventory_id, article_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.object_detail
 ORDER BY inventory_id, object_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.article_tags
 ORDER BY inventory_id, article_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.group_change
 ORDER BY inventory_id, kind, object_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.saved_search
 ORDER BY inventory_id, actor_id, search_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.definition_grant_change
 ORDER BY inventory_id, member_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.search_grant_change
 ORDER BY inventory_id, member_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.field_definition
 ORDER BY inventory_id, field_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.record_value
 ORDER BY inventory_id, field_id, record_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.fitment_change
 ORDER BY inventory_id, component_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.component_designation
 ORDER BY inventory_id, object_id;
SELECT extract(epoch FROM changed_at) FROM depot.article_merge
 ORDER BY inventory_id, original_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.article_identity_change
 ORDER BY inventory_id, article_id, revision;
SELECT extract(epoch FROM changed_at) FROM depot.category_change
 ORDER BY inventory_id, article_id, revision;
