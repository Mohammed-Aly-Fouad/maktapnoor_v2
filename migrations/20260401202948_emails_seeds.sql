-- Add migration script here
-- 1. تصفير الجدول وإعادة العداد لضمان الترتيب
TRUNCATE TABLE public.emails RESTART IDENTITY CASCADE;

-- 2. إدخال 100 بريد إلكتروني مرتبط بالـ 100 مستخدم السابقين
INSERT INTO public.emails (
    user_id, 
    address, 
    is_primary, 
    is_active
)
SELECT 
    i,                                  -- user_id من 1 إلى 100
    LOWER('user' || i || '@example.com'), -- توليد بريد إلكتروني فريد لكل مستخدم
    true,                               -- تعيين البريد كبريد أساسي
    true                                -- حالة النشاط: نشط
FROM generate_series(1, 100) AS i;

-- 3. التحقق من ربط البيانات
-- استعراض أول 5 مستخدمين مع إيميلاتهم للتأكد
SELECT 
    u.id, 
    u.first_name, 
    u.last_name, 
    e.address AS primary_email
FROM public.users u
JOIN public.emails e ON u.id = e.user_id
WHERE e.is_primary = true
LIMIT 5;