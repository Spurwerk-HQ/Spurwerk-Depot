UPDATE depot.original
SET storage_id = 101,
    content_hash = decode('383a204bd38f286102d049fc07b7482ba4d4e53e9c64aa764c879cd19b2f4afa', 'hex')
WHERE inventory = 1 AND object_id = 1 AND storage_id = 100;
