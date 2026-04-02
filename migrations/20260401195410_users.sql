-- Add migration script here
-- 1. Drop if exists for a clean start
DROP TABLE IF EXISTS public.users CASCADE;

CREATE TABLE IF NOT EXISTS public.users (
    -- Internal Primary Key
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    
    -- Public/External Identifier
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    -- Personal Information
    first_name varchar(100) NOT NULL,
    last_name varchar(100) NOT NULL,
    birth_date date NOT NULL,
    
    -- Security & RBAC
    role_id bigint NOT NULL,
    password_hash text NOT NULL,
    
    -- Status & Soft Delete
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz,
    
    -- Audit Timestamps
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- Constraints
    CONSTRAINT fk_user_role FOREIGN KEY (role_id) 
        REFERENCES public.roles (id) 
        ON UPDATE CASCADE 
        ON DELETE RESTRICT
);

-- 2. Set ownership (matching your postgres convention)
ALTER TABLE public.users OWNER TO postgres;

-- 3. Create the Trigger
CREATE OR REPLACE TRIGGER update_users_modtime
    BEFORE UPDATE ON public.users
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();