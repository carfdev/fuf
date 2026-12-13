-- Test fixture only. Apply to a fresh, disposable fuf_user_repository_test database.
CREATE TABLE public.users (
    id uuid PRIMARY KEY,
    personal_identity_number text NOT NULL UNIQUE,
    email text,
    phone text,
    status text NOT NULL
);
