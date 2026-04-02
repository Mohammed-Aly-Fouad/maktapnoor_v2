-- Add migration script here
-- 1. Create the function first
CREATE OR REPLACE FUNCTION public.update_modified_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$ language 'plpgsql';

-- 2. Create the countries table (Plural as requested)
CREATE TABLE IF NOT EXISTS public.countries (
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    iso_alpha3 char(3) NOT NULL,
    name_en varchar(100) NOT NULL,
    name_ar varchar(100) NOT NULL,
    
    flag_emoji varchar(20), 
    flag_link text, 
    
    calling_code varchar(10) NOT NULL,
    
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz, 
    
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,

    CONSTRAINT uk_country_iso_alpha3 UNIQUE (iso_alpha3),
    CONSTRAINT uk_country_name_en UNIQUE (name_en),
    CONSTRAINT uk_country_name_ar UNIQUE (name_ar)
);

-- 3. Set ownership
ALTER TABLE public.countries OWNER TO postgres;

-- 4. Create the trigger (Now it will find the function)
CREATE OR REPLACE TRIGGER update_countries_modtime
    BEFORE UPDATE ON public.countries
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();