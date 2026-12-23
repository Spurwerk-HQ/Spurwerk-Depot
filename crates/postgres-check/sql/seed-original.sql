INSERT INTO depot.original (inventory, object_id, storage_id, content_hash)
SELECT 1, object_id, 100,
       decode('cdb6ce68f558c8e5deadade3825b064615251005b8ee1236d23a7f303607130c', 'hex')
FROM (VALUES (1), (2)) AS articles(object_id);
