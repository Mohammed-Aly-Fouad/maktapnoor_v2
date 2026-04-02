-- Add migration script here
-- 1. تصفير الجدول وإعادة العداد
TRUNCATE TABLE public.mobiles RESTART IDENTITY CASCADE;

-- 2. إدخال 100 رقم هاتف مرتبط بـ 100 مستخدم
INSERT INTO public.mobiles (
    user_id, 
    country_id, 
    number, 
    is_primary, 
    is_whatsapp,
    is_active
)
SELECT 
    i,                          -- user_id from 1 to 100
    52,                         -- country_id for Egypt (as per your previous script)
    '01' || 
    (CASE 
        WHEN i % 4 = 0 THEN '0' -- Vodafone
        WHEN i % 4 = 1 THEN '1' -- Etisalat
        WHEN i % 4 = 2 THEN '2' -- Orange
        ELSE '5'                -- WE
    END) || 
    LPAD(i::text, 8, '0'),      -- Generates a unique 11-digit number
    true,                       -- Set as Primary mobile
    (CASE 
        WHEN i % 2 = 0 THEN true 
        ELSE false 
    END),                       -- 50% chance of having WhatsApp
    true                        -- active
FROM generate_series(1, 100) AS i;

-- 3. التحقق من البيانات الناتجة
SELECT 
    u.first_name, 
    m.number, 
    m.is_whatsapp 
FROM public.users u
JOIN public.mobiles m ON u.id = m.user_id
LIMIT 10;