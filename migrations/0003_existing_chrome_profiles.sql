ALTER TABLE profiles
    ADD COLUMN storage_kind TEXT NOT NULL DEFAULT 'managed'
        CHECK (storage_kind IN ('managed', 'existing'));

ALTER TABLE profiles
    ADD COLUMN chrome_profile_directory TEXT NOT NULL DEFAULT 'Default';

ALTER TABLE profiles
    ADD COLUMN user_data_root_path TEXT;

CREATE UNIQUE INDEX idx_profiles_existing_location
    ON profiles(user_data_root_path, chrome_profile_directory)
    WHERE storage_kind = 'existing';
