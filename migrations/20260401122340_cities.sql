-- Add migration script here
-- Table: public.cities
CREATE TABLE IF NOT EXISTS public.cities (
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    name_ar varchar(100) NOT NULL,
    name_en varchar(100) NOT NULL,
    
    -- Linked only to governorate (Country is inferred via the governorate)
    governorate_id bigint NOT NULL,
    
    -- Status & Soft Delete
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz, 
    
    -- Timestamps
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- THE RULES: No two cities in the same governorate can have the same name
    CONSTRAINT uk_city_name_en_per_gov UNIQUE (governorate_id, name_en),
    CONSTRAINT uk_city_name_ar_per_gov UNIQUE (governorate_id, name_ar),
    
    -- Relationship
    CONSTRAINT fk_city_governorate FOREIGN KEY (governorate_id)
        REFERENCES public.governorates (id)
        ON UPDATE CASCADE
        ON DELETE CASCADE
);

-- Ownership
ALTER TABLE public.cities OWNER TO postgres;

-- Optimization Indexes
CREATE INDEX IF NOT EXISTS idx_city_gov_id ON public.cities (governorate_id);
CREATE INDEX IF NOT EXISTS idx_city_active_status ON public.cities (is_active) WHERE is_active = true;

-- Trigger for automatic updated_at
CREATE OR REPLACE TRIGGER update_cities_modtime
    BEFORE UPDATE ON public.cities
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();