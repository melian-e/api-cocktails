-- Add migration script here
CREATE TABLE drinks (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

CREATE TRIGGER updated_at_for_drink BEFORE UPDATE ON drinks FOR EACH ROW EXECUTE PROCEDURE updated_at_column();