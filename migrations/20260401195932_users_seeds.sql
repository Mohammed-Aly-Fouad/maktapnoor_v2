-- Add migration script here
-- 1. تصفير الجدول وإعادة العداد (Optional if you want a clean start)
TRUNCATE TABLE public.users RESTART IDENTITY CASCADE;

-- 2. إدخال 100 مستخدم تجريبي
INSERT INTO public.users (
    first_name, 
    last_name, 
    birth_date, 
    role_id, 
    password_hash, 
    is_active
)
SELECT 
    'FirstName_' || i,                          -- Unique First Name
    'LastName_' || i,                           -- Unique Last Name
    '1980-01-01'::date + (i || ' days')::interval, -- Incremental birth dates
    7,                                          -- All assigned to USER role
    '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewdBPj4U3XO3uKHK', -- Dummy Hash (e.g., 'password123')
    true                                        -- All active
FROM generate_series(1, 100) AS i;

-- 3. التحقق من البيانات
SELECT count(*) FROM public.users WHERE role_id = 7;