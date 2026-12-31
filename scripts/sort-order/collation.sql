-- Does the column collation keep short-id 0.6 ordered IDs in creation order?
-- Makes 5,000 IDs, one per millisecond, and counts the IDs that sort before the previous one.
-- Random bytes come from md5, so the result is the same on every run. Needs ICU support.
-- Usage: psql -f collation.sql
CREATE TEMP TABLE ids AS
SELECT n,
       translate(
         encode(substring(int8send(1798761600000000 + n * 1000) FROM 2)  -- 7-byte timestamp
                || substring(decode(md5(n::text), 'hex') FROM 1 FOR 3),  -- 3 "random" bytes
                'base64'),
         'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=',
         '-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz') AS id
FROM generate_series(0, 4999) AS n;

SELECT count(*) FILTER (WHERE id COLLATE "C"           < prev COLLATE "C")           AS wrong_with_c,
       count(*) FILTER (WHERE id COLLATE "en-US-x-icu" < prev COLLATE "en-US-x-icu") AS wrong_with_en_us_icu,
       count(prev) AS compared
FROM (SELECT id, lag(id) OVER (ORDER BY n) AS prev FROM ids) AS pairs;

SELECT version(), (SELECT collversion FROM pg_collation WHERE collname = 'en-US-x-icu') AS icu_collation_version;
SELECT min(id COLLATE "C") AS first_id, max(id COLLATE "C") AS last_id FROM ids;
