-- Add migration script here
-- 1. تصفير الجدول قبل الإدخال
TRUNCATE TABLE public.services RESTART IDENTITY CASCADE;

-- 2. إدخال خدمات المنصات الحكومية والرقمية المصرية
INSERT INTO public.services (
    name_en, 
    name_ar, 
    description_en, 
    description_ar, 
    logo_url, 
    service_url, 
    manual_url
) 
VALUES
(
    'Social Housing Fund', 
    'صندوق التمويل العقاري', 
    'Apply for social housing units and track your application status.', 
    'التقديم على وحدات الإسكان الاجتماعي ومتابعة حالة الطلب.', 
    'https://img.icons8.com/color/512/home-address.png', 
    'https://shmff.gov.eg/', 
    'https://shmff.gov.eg/manual'
),
(
    'Housing & Development Bank Units', 
    'تقديم شقق بنك الإسكان والتعمير', 
    'Booking and applying for housing units via HDB portal.', 
    'حجز والتقديم على الوحدات السكنية عبر بوابة بنك الإسكان والتعمير.', 
    'https://img.icons8.com/color/512/bank.png', 
    'https://hdb-egy.com/', 
    'https://hdb-egy.com/guide'
),
(
    'Ministry of Manpower Services', 
    'وزارة القوى العاملة', 
    'Registration for workers and tracking employment opportunities.', 
    'تسجيل العمالة غير المنتظمة ومتابعة فرص العمل.', 
    'https://img.icons8.com/color/512/worker-male.png', 
    'https://manpower.gov.eg/', 
    'https://manpower.gov.eg/faq'
),
(
    'Health Insurance Clinic Booking', 
    'منظومة حجز عيادات التأمين الصحي', 
    'Online appointment booking for health insurance clinics.', 
    'حجز المواعيد إلكترونياً لعيادات التأمين الصحي.', 
    'https://img.icons8.com/color/512/hospital-sign.png', 
    'http://www.hio.gov.eg/', 
    'http://www.hio.gov.eg/help'
),
(
    'Social Housing Complaints', 
    'شكاوى صندوق التمويل العقاري', 
    'Submit and follow up on complaints regarding housing units.', 
    'تقديم ومتابعة الشكاوى المتعلقة بوحدات الإسكان.', 
    'https://img.icons8.com/color/512/complaint.png', 
    'https://shmff.gov.eg/complaints', 
    'https://shmff.gov.eg/complaints-manual'
),
(
    'New Urban Communities Authority', 
    'هيئة المجتمعات العمرانية', 
    'Services for new cities and urban land allocations.', 
    'خدمات المدن الجديدة وتخصيص الأراضي العمرانية.', 
    'https://img.icons8.com/color/512/city.png', 
    'http://www.newcities.gov.eg/', 
    'http://www.newcities.gov.eg/manual'
),
(
    'Thanaweya Amma Examination Forms', 
    'استمارات الثانوية العامة', 
    'Electronic registration for high school final exams.', 
    'التسجيل الإلكتروني لاستمارات امتحانات الثانوية العامة.', 
    'https://img.icons8.com/color/512/student-registration.png', 
    'https://moe-register.emis.gov.eg/', 
    'https://moe-register.emis.gov.eg/guide'
),
(
    'University Coordination Portal', 
    'موقع التنسيق للجامعات', 
    'Electronic coordination for university admissions.', 
    'التنسيق الإلكتروني للقبول بالجامعات والمعاهد.', 
    'https://img.icons8.com/color/512/university.png', 
    'https://tansik.digital.gov.eg/', 
    'https://tansik.digital.gov.eg/manual'
),
(
    'Digital Egypt Portal', 
    'بوابة مصر الرقمية', 
    'Comprehensive platform for all government digital services.', 
    'المنصة الشاملة لكافة الخدمات الحكومية الرقمية.', 
    'https://img.icons8.com/color/512/egypt.png', 
    'https://digital.gov.eg/', 
    'https://digital.gov.eg/about'
),
(
    'Insurance Number Inquiry', 
    'الاستعلام عن الرقم التأميني', 
    'Instant inquiry about social insurance numbers.', 
    'الاستعلام الفوري عن الرقم التأميني بالرقم القومي.', 
    'https://img.icons8.com/color/512/id-card.png', 
    'https://www.nosi.gov.eg/', 
    'https://www.nosi.gov.eg/manual'
);