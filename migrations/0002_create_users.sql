CREATE TABLE public.users (
    id uuid,
    personal_identity_number text NOT NULL,
    email text,
    phone text,
    status text NOT NULL,

    CONSTRAINT users_pkey PRIMARY KEY (id),
    CONSTRAINT users_personal_identity_number_key UNIQUE (personal_identity_number)
);
