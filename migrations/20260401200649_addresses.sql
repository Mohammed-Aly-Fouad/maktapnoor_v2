-- 1. Drop if exists for a fresh start
DROP TABLE IF EXISTS public.addresses CASCADE;

CREATE TABLE IF NOT EXISTS public.addresses (
    -- Internal Primary Key
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    
    -- Public/External Identifier
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    -- Relationships
    user_id bigint NOT NULL,
    city_id bigint NOT NULL, -- Plural reference to 'cities'
    district_id bigint DEFAULT NULL, -- New field, nullable
    
    -- Address Details
    address_line text NOT NULL,
    postal_code varchar(20) DEFAULT NULL, -- Explicit default null
    
    -- Status & Soft Delete
    is_primary boolean NOT NULL DEFAULT false,
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz,
    
    -- Audit Timestamps
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- Foreign Key Constraints (Assuming plural table names)
    CONSTRAINT fk_address_user FOREIGN KEY (user_id) 
        REFERENCES public.users (id) ON DELETE CASCADE,
    CONSTRAINT fk_addresses_city FOREIGN KEY (city_id) 
        REFERENCES public.cities (id) ON UPDATE CASCADE,
    CONSTRAINT fk_address_district FOREIGN KEY (district_id) 
        REFERENCES public.districts (id) ON UPDATE CASCADE
);

-- 2. Set ownership
ALTER TABLE public.addresses OWNER TO postgres;

-- 3. Unique Index: Only one 'is_primary' address per user
CREATE UNIQUE INDEX IF NOT EXISTS uk_addresses_primary_user
    ON public.addresses (user_id)
    WHERE (is_primary = true AND deleted_at IS NULL);

-- 4. Create the Trigger
CREATE OR REPLACE TRIGGER update_address_modtime
    BEFORE UPDATE ON public.addresses
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();-- Add migration script here
