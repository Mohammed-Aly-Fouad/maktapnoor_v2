-- Add migration script here
-- Drop if exists to ensure a truly fresh start
DROP TABLE IF EXISTS public.roles CASCADE;

CREATE TABLE IF NOT EXISTS public.roles (
    -- Internal Primary Key
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    
    -- Public/External Identifier
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    -- Core Data
    role_name varchar(50) NOT NULL,
    description text, -- Optional: added for better role management
    
    -- Status & Soft Delete
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz, 
    
    -- Audit Timestamps
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- Constraints
    CONSTRAINT uk_roles_role_name UNIQUE (role_name)
);

-- 2. Set ownership
ALTER TABLE public.roles OWNER TO postgres;

-- 3. Create the Trigger for updated_at
CREATE OR REPLACE TRIGGER update_roles_modtime
    BEFORE UPDATE ON public.roles
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();