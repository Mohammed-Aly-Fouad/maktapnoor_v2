-- 1. Drop if exists for a fresh start
DROP TABLE IF EXISTS public.reques_statuses CASCADE;

CREATE TABLE IF NOT EXISTS public.request_statuses (
    -- Internal Primary Key
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    
    -- Public/External Identifier
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    -- Status Info (Bilingual)
    name_en varchar(50) NOT NULL,
    name_ar varchar(50) NOT NULL,
    
    -- UI Helper
    color_code varchar(7) DEFAULT '#6c757d', 
    
    -- Status & Soft Delete
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz,
    
    -- Audit Timestamps
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- Constraints
    CONSTRAINT uk_request_statuses_name_en UNIQUE (name_en),
    CONSTRAINT uk_request_statuses_name_ar UNIQUE (name_ar)
);

-- 2. Set ownership
ALTER TABLE public.request_statuses OWNER TO postgres;

-- 3. Create the Trigger
CREATE OR REPLACE TRIGGER update_request_statuses_modtime
    BEFORE UPDATE ON public.request_statuses
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();