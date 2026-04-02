-- Add migration script here
-- 1. Clear existing data
TRUNCATE TABLE public.user_identifications RESTART IDENTITY CASCADE;

-- 2. Insert 100 identification records
INSERT INTO public.user_identifications (
    user_id, 
    identification_type_id, 
    issuing_country_id, 
    nationality_id, 
    birth_governorate_id,
    document_number, 
    issuance_date, 
    expiry_date, 
    is_primary,
    is_active
)
SELECT 
    i,                                      -- users_id (1 to 100)
    1,                                      -- identification_types_id (National ID)
    52,                                     -- issuing_countries_id (Egypt)
    52,                                     -- nationality_id (Egyptian)
    (FLOOR(RANDOM() * 27) + 1),            -- birth_governorates_id (Random 1-27)
    (CASE 
        WHEN i % 2 = 0 THEN '2' 
        ELSE '3' 
    END) || LPAD((FLOOR(RANDOM() * 99))::text, 2, '0') || 
    LPAD((FLOOR(RANDOM() * 12) + 1)::text, 2, '0') || 
    LPAD((FLOOR(RANDOM() * 28) + 1)::text, 2, '0') || 
    LPAD(i::text, 7, '0'),                 -- Generates a 14-digit style National ID
    CURRENT_DATE - (INTERVAL '1 day' * (FLOOR(RANDOM() * 1000))), -- Random issuance last ~3 years
    CURRENT_DATE + (INTERVAL '1 day' * (FLOOR(RANDOM() * 2000))), -- Random expiry in the future
    true,                                   -- Set as primary identity
    true                                    -- Active
FROM generate_series(1, 100) AS i;

-- 3. Verification Query
SELECT 
    u.first_name, 
    t.name_ar as id_type, 
    ui.document_number, 
    g.name_ar as birth_place
FROM public.user_identifications ui
JOIN public.users u ON ui.user_id = u.id
JOIN public.identification_types t ON ui.identification_type_id = t.id
JOIN public.governorates g ON ui.birth_governorate_id = g.id
LIMIT 5;