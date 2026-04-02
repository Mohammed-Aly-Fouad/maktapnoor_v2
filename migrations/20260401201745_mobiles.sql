-- Add migration script here
-- 1. Drop if exists for a fresh start
DROP TABLE IF EXISTS public.mobiles CASCADE;

CREATE TABLE IF NOT EXISTS public.mobiles (
    -- Internal Primary Key
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    
    -- Public/External Identifier
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    -- Relationships (Standardizing to singular_id)
    user_id bigint NOT NULL,
    country_id bigint NOT NULL, 
    
    -- Phone Data
    number varchar(50) NOT NULL,
    is_primary boolean NOT NULL DEFAULT false,
    is_whatsapp boolean NOT NULL DEFAULT false,
    
    -- Status & Soft Delete
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz,
    
    -- Audit Timestamps
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- Constraints
    -- Ensuring a phone number is unique per country (prevents duplicate entries)
    CONSTRAINT uk_mobile_number_country UNIQUE (number, country_id),
    
    CONSTRAINT fk_mobile_user FOREIGN KEY (user_id) 
        REFERENCES public.users (id) ON DELETE CASCADE,
        
    CONSTRAINT fk_mobile_country FOREIGN KEY (country_id) 
        REFERENCES public.countries (id) ON UPDATE CASCADE
);

-- 2. Set ownership
ALTER TABLE public.mobiles OWNER TO postgres;

-- 3. Unique Index: Only one 'is_primary' mobile per user
CREATE UNIQUE INDEX IF NOT EXISTS uk_mobile_primary_user
    ON public.mobiles (user_id)
    WHERE (is_primary = true AND deleted_at IS NULL);

-- 4. Create the Trigger
CREATE OR REPLACE TRIGGER update_mobile_modtime
    BEFORE UPDATE ON public.mobiles
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();