-- Add migration script here
-- 1. Drop if exists for a clean start
DROP TABLE IF EXISTS public.identification_types CASCADE;

CREATE TABLE IF NOT EXISTS public.identification_types (
    -- Internal Primary Key (Matching your bigint standard)
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    
    -- Public/External Identifier
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    -- Core Data
    slug varchar(50) NOT NULL UNIQUE, -- e.g., 'national_id', 'passport'
    name_en varchar(100) NOT NULL,
    name_ar varchar(100) NOT NULL,
    
    -- Suggestions: Validation logic
    regex_pattern text, -- To validate the ID format on the backend/frontend
    description_ar text,
    
    -- Status & Soft Delete
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz,
    
    -- Audit Timestamps
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- 2. Set ownership
ALTER TABLE public.identification_types OWNER TO postgres;

-- 3. Create the Trigger
CREATE OR REPLACE TRIGGER update_identification_types_modtime
    BEFORE UPDATE ON public.identification_types
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();