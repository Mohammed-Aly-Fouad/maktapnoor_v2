-- Add migration script here
-- 1. Reset the table and ID counter
TRUNCATE TABLE public.roles RESTART IDENTITY CASCADE;

-- 2. Insert roles including the new BROKER role
INSERT INTO public.roles (role_name, description, is_active)
VALUES 
(
    'SUPER_ADMIN', 
    'Full system access including infrastructure and system configurations (مدير النظام العام)', 
    true
),
(
    'ADMIN', 
    'Administrative access to manage users and business data (مسؤول نظام)', 
    true
),
(
    'MANAGER', 
    'Management tools, reports, and department oversight (مدير قسم)', 
    true
),
(
    'BROKER', 
    'Intermediary access for managing client deals and commissions (وسيط / بروكر)', 
    true
),
(
    'EDITOR', 
    'Can create and edit content or records (محرر بيانات)', 
    true
),
(
    'SUPPORT', 
    'Technical assistance and view-only logs (الدعم الفني)', 
    true
),
(
    'USER', 
    'Standard account with basic access (مستخدم)', 
    true
),
(
    'GUEST', 
    'Read-only access to public components (زائر)', 
    true
);