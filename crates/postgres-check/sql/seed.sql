INSERT INTO depot.permission VALUES (1, 1), (1, 2), (2, 1);
INSERT INTO depot.lot (inventory, article, owned) VALUES
    (1, 1, 1), (1, 2, 12), (1, 3, 1), (2, 1, 1);
INSERT INTO depot.original VALUES
    (1, 1, 100, decode('cdb6ce68f558c8e5deadade3825b064615251005b8ee1236d23a7f303607130c', 'hex'));
