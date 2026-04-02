-- Add migration script here
-- 1. تصفير الجدول وإعادة العداد
TRUNCATE TABLE public.identification_types RESTART IDENTITY CASCADE;

-- 2. إدخال أنواع الهوية الأساسية والإضافية
INSERT INTO public.identification_types (
    slug, 
    name_en, 
    name_ar, 
    regex_pattern
) 
VALUES
(
    'national_id', 
    'National ID', 
    'الرقم القومي', 
    '^[23][0-9]{13}$'
),
(
    'passport', 
    'Passport', 
    'جواز السفر', 
    '^[A-Z][0-9]{8}$'
),
(
    'driving_license', 
    'Driving License', 
    'رخصة قيادة', 
    NULL -- Patterns vary by vehicle type
),
(
    'refugee_card', 
    'Refugee Card (UNHCR)', 
    'كارت المفوضية (لاجئ)', 
    '^[0-9\-]{10,20}$'
),
(
    'residential_card', 
    'Residential Card (Foreigners)', 
    'بطاقة إقامة (للأجانب)', 
    NULL
),
(
    'birth_certificate', 
    'Birth Certificate (Triple Number)', 
    'شهادة الميلاد (الرقم الثلاثي)', 
    NULL
);

-- 3. التحقق من البيانات
SELECT slug, name_ar, is_active FROM public.identification_types;