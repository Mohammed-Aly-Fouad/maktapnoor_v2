-- 1. تصفير الجدول وإعادة العداد
TRUNCATE TABLE public.addresses RESTART IDENTITY CASCADE;

-- 2. إدخال 100 عنوان مرتبط بـ 100 مستخدم
INSERT INTO public.addresses (
    user_id, 
    city_id, 
    district_id, 
    address_line, 
    postal_code, 
    is_primary, 
    is_active
)
SELECT 
    i,                          -- user_id from 1 to 100
    (CASE 
        WHEN i % 2 = 0 THEN 1   -- Even IDs get City 1 (e.g. Cairo)
        ELSE 2                  -- Odd IDs get City 2 (e.g. Alexandria)
    END),
    NULL,                       -- district_id default to NULL
    'Street ' || i || ', Building ' || (i + 10) || ', Floor ' || (i % 5 + 1), -- Dynamic address
    CASE 
        WHEN i % 5 = 0 THEN '11511' -- Sample postal codes
        ELSE NULL                -- Default to NULL for others
    END,
    true,                       -- Set as Primary Address
    true                        -- active
FROM generate_series(1, 100) AS i;

-- 3. التحقق من صحة الربط
SELECT 
    u.first_name, 
    u.last_name, 
    a.address_line, 
    a.city_id 
FROM public.users u
JOIN public.addresses a ON u.id = a.user_id
LIMIT 5;-- Add migration script here
