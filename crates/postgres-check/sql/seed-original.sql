INSERT INTO depot.original (inventory, object_id, storage_id, content_hash)
SELECT 1, object_id, 100,
       decode(CASE current_database()
           WHEN 'inventory' THEN 'cdb6ce68f558c8e5deadade3825b064615251005b8ee1236d23a7f303607130c'
           WHEN 'provided' THEN '279d4fa831c70e891b47a49cf223e9a4e1a11580083c83eb37a5fae14fa96847'
       END, 'hex')
FROM (VALUES (1), (2)) AS articles(object_id);
