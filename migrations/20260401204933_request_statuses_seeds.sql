-- Add migration script here
TRUNCATE TABLE public.request_statuses RESTART IDENTITY CASCADE;

INSERT INTO public.request_statuses (name_en, name_ar, color_code) 
VALUES
('Draft', 'مسودة', '#6c757d'),
('Pending', 'قيد الانتظار', '#ffc107'),
('Under Review', 'قيد المراجعة', '#fd7e14'),     -- NEW: Active human checking
('Awaiting Info', 'بانتظار بيانات', '#e83e8c'),   -- NEW: Action needed from User
('Approved', 'مقبول', '#28a745'),
('Payment Pending', 'بانتظار الدفع', '#20c997'), -- NEW: Waiting for the deposit
('In Progress', 'قيد التنفيذ', '#17a2b8'),
('On Hold', 'متوقف مؤقتاً', '#6f42c1'),          -- NEW: Internal delay
('Completed', 'مكتمل', '#007bff'),
('Rejected', 'مرفوض', '#dc3545'),
('Cancelled', 'ملغي', '#343a40');