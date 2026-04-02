-- Add migration script here
-- Table: public.governorates
CREATE TABLE IF NOT EXISTS public.governorates (
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    -- ISO 3166-2 Standard (e.g., 'EG-C', 'EG-GZ')
    iso_3166_2 varchar(10) NOT NULL,
    
    -- Added National ID Code (Default NULL)
    -- This is useful for mapping to local government systems
    nat_id_code varchar(10) DEFAULT NULL,
    
    name_ar varchar(100) NOT NULL,
    name_en varchar(100) NOT NULL,
    
    -- Parent Relationship
    country_id bigint NOT NULL,
    
    -- Status & Soft Delete
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz, 
    
    -- Audit Timestamps
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- Constraints
    CONSTRAINT uk_gov_iso_3166_2 UNIQUE (iso_3166_2),
    CONSTRAINT uk_gov_name_ar_per_country UNIQUE (country_id, name_ar),
    CONSTRAINT uk_gov_name_en_per_country UNIQUE (country_id, name_en),
    
    -- Foreign Key
    CONSTRAINT fk_governorate_country FOREIGN KEY (country_id)
        REFERENCES public.countries (id)
        ON UPDATE CASCADE
        ON DELETE RESTRICT
);

-- Ownership
ALTER TABLE public.governorates OWNER TO postgres;

-- Indexes
CREATE INDEX IF NOT EXISTS idx_govs_uuid ON public.governorates (uuid);
CREATE INDEX IF NOT EXISTS idx_govs_active ON public.governorates (is_active) WHERE is_active = true;
CREATE INDEX IF NOT EXISTS idx_govs_country ON public.governorates (country_id);

-- Trigger for updated_at
CREATE OR REPLACE TRIGGER update_governorates_modtime
    BEFORE UPDATE ON public.governorates
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();