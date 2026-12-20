CREATE TABLE IF NOT EXISTS betclic_archive_files (
    source_path TEXT NOT NULL,
    archive_root TEXT NOT NULL,
    file_stamp TEXT NOT NULL,
    days_json TEXT NOT NULL,
    PRIMARY KEY (source_path, archive_root)
);
