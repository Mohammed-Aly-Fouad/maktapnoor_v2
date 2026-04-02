-- 1. Drop if exists for a fresh start
DROP TABLE IF EXISTS public.emails CASCADE;

CREATE TABLE IF NOT EXISTS public.emails (
    -- Internal Primary Key
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    
    -- Public/External Identifier
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    -- Relationships
    user_id bigint NOT NULL,
    
    -- Email Data
    address varchar(255) NOT NULL,
    is_primary boolean NOT NULL DEFAULT false,
    
    -- Status & Soft Delete
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz,
    
    -- Audit Timestamps
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- Constraints
    CONSTRAINT uk_email_address UNIQUE (address),
    CONSTRAINT fk_email_user FOREIGN KEY (user_id) 
        REFERENCES public.users (id) ON DELETE CASCADE
);

-- 2. Set ownership
ALTER TABLE public.emails OWNER TO postgres;

-- 3. Unique Index: Only one 'is_primary' email per user (ignoring deleted ones)
CREATE UNIQUE INDEX IF NOT EXISTS uk_email_primary_user
    ON public.emails (user_id)
    WHERE (is_primary = true AND deleted_at IS NULL);

-- 4. Create the Trigger
CREATE OR REPLACE TRIGGER update_emails_modtime
    BEFORE UPDATE ON public.emails
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();-- Add migration script here
