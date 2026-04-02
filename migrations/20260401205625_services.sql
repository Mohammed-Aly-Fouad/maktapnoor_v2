-- Add migration script here
-- 1. Drop if exists for a fresh start
DROP TABLE IF EXISTS public.services CASCADE;

CREATE TABLE IF NOT EXISTS public.services (
    -- Internal Primary Key
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    
    -- Public/External Identifier
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    -- Core Data (Bilingual)
    name_en varchar(150) NOT NULL,
    name_ar varchar(150) NOT NULL,
    description_en text,
    description_ar text,
    
    -- Assets & Online Links
    logo_url text,    -- URL to the service icon/logo (e.g., S3 or Cloudinary)
    service_url text, -- The main link to the online service
    manual_url text,  -- Link to guides/documentation
    
    -- Status & Soft Delete
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz,
    
    -- Audit Timestamps
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- Constraints
    CONSTRAINT uk_service_name_en UNIQUE (name_en),
    CONSTRAINT uk_service_name_ar UNIQUE (name_ar)
);

-- 2. Set ownership
ALTER TABLE public.services OWNER TO postgres;

-- 3. Create the Trigger
CREATE OR REPLACE TRIGGER update_services_modtime
    BEFORE UPDATE ON public.services
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();