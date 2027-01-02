BEGIN;
SET LOCAL search_path = pg_catalog;

LOCK TABLE depot.schema_version IN SHARE ROW EXCLUSIVE MODE;
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM depot.schema_version WHERE version = 45) THEN
        RAISE EXCEPTION 'expected inventory version forty-five' USING ERRCODE = '55000';
    END IF;
END;
$migration$;

CREATE TYPE depot.tag_item AS (
    article_id bigint,
    revision bigint,
    previous_tags depot.article_text[],
    proposed_tags depot.article_text[]
);

CREATE TYPE depot.tag_review AS (
    inventory_id bigint,
    actor_id bigint,
    selection bigint[],
    action depot.tag_action,
    label depot.article_text,
    items depot.tag_item[]
);

CREATE FUNCTION depot.review_tags(
    selected_inventory bigint, actor bigint, selection bigint[], action depot.tag_action,
    label depot.article_text
)
RETURNS depot.tag_review
LANGUAGE sql STABLE STRICT SECURITY INVOKER
SET search_path = pg_catalog
BEGIN ATOMIC
    SELECT selected_inventory, actor, selection, action, label,
           array_agg(ROW(article_id, revision, previous_tags, proposed_tags)::depot.tag_item
                     ORDER BY ordinality)
      FROM depot.preview_tags(selected_inventory, actor, selection, action, label) WITH ORDINALITY
    HAVING count(*) > 0;
END;

REVOKE EXECUTE ON FUNCTION depot.review_tags FROM PUBLIC;

-- An article has a lockable row even before the first tag assignment.
CREATE FUNCTION depot.lock_tag_article() RETURNS trigger
LANGUAGE plpgsql SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
BEGIN
    PERFORM FROM depot.article
     WHERE inventory_id = NEW.inventory_id AND article_id = NEW.article_id
       FOR NO KEY UPDATE;
    RETURN NEW;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.lock_tag_article FROM PUBLIC;

CREATE TRIGGER serialise_tag_insert BEFORE INSERT ON depot.article_tags
    FOR EACH ROW EXECUTE FUNCTION depot.lock_tag_article();

CREATE FUNCTION depot.confirm_tags(
    selected_inventory bigint, actor bigint, approved depot.tag_review
)
RETURNS integer
LANGUAGE plpgsql VOLATILE STRICT SECURITY INVOKER
SET search_path = pg_catalog
AS $function$
DECLARE
    checked depot.tag_review;
    changed integer;
BEGIN
    IF current_setting('transaction_isolation') <> 'read committed'
       OR approved.inventory_id IS DISTINCT FROM selected_inventory
       OR approved.actor_id IS DISTINCT FROM actor
       OR (cardinality(approved.selection) BETWEEN 1 AND 100) IS NOT TRUE
       OR cardinality(approved.items) IS DISTINCT FROM cardinality(approved.selection) THEN
        RETURN NULL;
    END IF;
    PERFORM FROM depot.active_membership
     WHERE inventory_id = selected_inventory AND account_id = actor
       AND member_role = 'owner' FOR SHARE;
    IF NOT FOUND THEN
        RETURN NULL;
    END IF;
    PERFORM FROM depot.article
     WHERE inventory_id = selected_inventory AND article_id = ANY(approved.selection)
     ORDER BY article_id FOR NO KEY UPDATE;

    checked := depot.review_tags(selected_inventory, actor, approved.selection,
                                 approved.action, approved.label);
    IF checked IS DISTINCT FROM approved THEN
        RETURN NULL;
    END IF;

    INSERT INTO depot.article_tags (inventory_id, article_id, revision, actor_id, tags)
    SELECT selected_inventory, article_id, revision + 1, actor, proposed_tags
      FROM unnest(checked.items)
     WHERE previous_tags IS DISTINCT FROM proposed_tags
     ORDER BY article_id;
    GET DIAGNOSTICS changed = ROW_COUNT;
    RETURN changed;
END;
$function$;

REVOKE EXECUTE ON FUNCTION depot.confirm_tags FROM PUBLIC;

UPDATE depot.schema_version SET version = 46;
COMMIT;
