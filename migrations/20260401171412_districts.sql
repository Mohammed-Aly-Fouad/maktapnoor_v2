-- Add migration script here
-- Add migration script here
-- Table: public.districts

CREATE TABLE IF NOT EXISTS public.districts (
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    name_ar varchar(100) NOT NULL,
    name_en varchar(100) NOT NULL,
    
    -- Linked only to City (Governorate/Country are inferred via the city)
    city_id bigint NOT NULL,
    
    -- Status & Soft Delete
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz, 
    
    -- Timestamps
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- THE RULES: No two districts in the same city can have the same name
    CONSTRAINT uk_district_name_en_per_city UNIQUE (city_id, name_en),
    CONSTRAINT uk_district_name_ar_per_city UNIQUE (city_id, name_ar),
    
    -- Relationship
    CONSTRAINT fk_district_city FOREIGN KEY (city_id)
        REFERENCES public.cities (id)
        ON UPDATE CASCADE
        ON DELETE CASCADE
);

-- Ownership
ALTER TABLE public.districts OWNER TO postgres;

-- Optimization Indexes
CREATE INDEX IF NOT EXISTS idx_district_city_id ON public.districts (city_id);
CREATE INDEX IF NOT EXISTS idx_district_active_status ON public.districts (is_active) WHERE is_active = true;

-- Trigger for automatic updated_at
CREATE OR REPLACE TRIGGER update_districts_modtime
    BEFORE UPDATE ON public.districts
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();