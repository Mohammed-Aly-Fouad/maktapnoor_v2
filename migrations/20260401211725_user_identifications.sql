-- Add migration script here
-- 1. Drop if exists for a fresh start
DROP TABLE IF EXISTS public.user_identifications CASCADE;

CREATE TABLE IF NOT EXISTS public.user_identifications (
    -- Internal Primary Key
    id bigint NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    
    -- Public/External Identifier
    uuid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    
    -- Relationships
    user_id bigint NOT NULL,
    identification_type_id bigint NOT NULL, -- Fixed to bigint to match types table
    issuing_country_id bigint NOT NULL,
    nationality_id bigint NOT NULL, -- New field referencing countries
    birth_governorate_id bigint,
    
    -- Document Details
    document_number varchar(50) NOT NULL,
    issuance_date date NOT NULL,
    expiry_date date NOT NULL,
    is_primary boolean NOT NULL DEFAULT false,
    
    -- Status & Soft Delete
    is_active boolean NOT NULL DEFAULT true,
    deleted_at timestamptz,
    
    -- Audit Timestamps
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- Constraints
    -- Ensuring a specific document type/number combo is unique per user
    CONSTRAINT uk_user_document_identity UNIQUE (user_id, identification_type_id, document_number),
    
    CONSTRAINT fk_user_identifications_user FOREIGN KEY (user_id) 
        REFERENCES public.users (id) ON DELETE CASCADE,
        
    CONSTRAINT fk_user_identification_type FOREIGN KEY (identification_type_id) 
        REFERENCES public.identification_types (id) ON UPDATE CASCADE,
        
    CONSTRAINT fk_user_identification_issuing_country FOREIGN KEY (issuing_country_id) 
        REFERENCES public.countries (id),
        
    CONSTRAINT fk_user_identification_nationality FOREIGN KEY (nationality_id) 
        REFERENCES public.countries (id),
        
    CONSTRAINT fk_user_identification_governorate FOREIGN KEY (birth_governorate_id) 
        REFERENCES public.governorates (id)
);

-- 2. Set ownership
ALTER TABLE public.user_identifications OWNER TO postgres;

-- 3. Unique Index: Only one 'is_primary' ID per user (ignoring deleted)
CREATE UNIQUE INDEX IF NOT EXISTS uk_user_identifications_primary_user
    ON public.user_identifications (user_id)
    WHERE (is_primary = true AND deleted_at IS NULL);

-- 4. Create the Trigger
CREATE OR REPLACE TRIGGER update_user_identification_modtime
    BEFORE UPDATE ON public.user_identifications
    FOR EACH ROW
    EXECUTE FUNCTION public.update_modified_column();