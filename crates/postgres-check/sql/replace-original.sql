UPDATE depot.original
SET storage_id = 101,
    content_hash = decode(CASE current_database()
        WHEN 'inventory' THEN '383a204bd38f286102d049fc07b7482ba4d4e53e9c64aa764c879cd19b2f4afa'
        WHEN 'provided' THEN '51405be896d2afd1a8af5c09ed44320bfc9b2091d4230e193976f05d2d1af38e'
    END, 'hex')
WHERE inventory = 1 AND object_id = 1 AND storage_id = 100;
