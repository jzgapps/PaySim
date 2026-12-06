-- PaySim: esquema inicial
CREATE TABLE users (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    google_sub  TEXT UNIQUE NOT NULL,
    email       TEXT NOT NULL,
    name        TEXT NOT NULL DEFAULT '',
    picture     TEXT NOT NULL DEFAULT '',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Sesiones de la consola (token opaco)
CREATE TABLE sessions (
    token       TEXT PRIMARY KEY,
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    origin      TEXT NOT NULL DEFAULT '',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at  TIMESTAMPTZ NOT NULL
);
CREATE INDEX idx_sessions_user ON sessions(user_id);

-- Estados OAuth (PKCE + csrf) mientras el usuario está en Google
CREATE TABLE oauth_states (
    state       TEXT PRIMARY KEY,
    verifier    TEXT NOT NULL,
    origin      TEXT NOT NULL DEFAULT '',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE api_keys (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id        UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    key            TEXT UNIQUE NOT NULL,
    app_name       TEXT NOT NULL,
    callback_url   TEXT NOT NULL DEFAULT '',
    merchant_name  TEXT NOT NULL DEFAULT '',
    merchant_id    TEXT NOT NULL DEFAULT '',
    months         INT NOT NULL CHECK (months IN (1, 2, 3, 6)),
    revoked        BOOLEAN NOT NULL DEFAULT FALSE,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at     TIMESTAMPTZ NOT NULL
);
CREATE INDEX idx_api_keys_user ON api_keys(user_id);

-- Transacciones de pago simuladas
CREATE TABLE transactions (
    id               UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    reference        TEXT UNIQUE NOT NULL,
    api_key_id       UUID NOT NULL REFERENCES api_keys(id) ON DELETE CASCADE,
    status           TEXT NOT NULL DEFAULT 'PENDIENTE', -- PENDIENTE|EXITOSO|CANCELADA|FALLIDA
    step             INT NOT NULL DEFAULT 0,            -- 0 datos, 1 logueado, 2 otp enviado, 3 exitoso

    -- datos del pagador (editables desde la página de selección)
    doc_type         TEXT NOT NULL DEFAULT 'CC',
    doc_number       TEXT NOT NULL DEFAULT '',
    customer_name    TEXT NOT NULL DEFAULT '',
    customer_email   TEXT NOT NULL DEFAULT '',
    customer_phone   TEXT NOT NULL DEFAULT '',
    customer_address TEXT NOT NULL DEFAULT '',

    -- dinero (original y convertido a COP)
    currency         TEXT NOT NULL DEFAULT 'COP',
    amount_minor     BIGINT NOT NULL,             -- monto original x100
    amount_cop       BIGINT NOT NULL,             -- monto en pesos COP (enteros)
    trm              DOUBLE PRECISION NOT NULL DEFAULT 1,

    -- comercio (del payload o de la apikey)
    merchant_name    TEXT NOT NULL DEFAULT '',
    merchant_id      TEXT NOT NULL DEFAULT '',

    -- banco / cuenta simulada
    bank             TEXT,

    -- OTP
    otp_code         TEXT,
    otp_expires_at   TIMESTAMPTZ,
    otp_attempts     INT NOT NULL DEFAULT 0,
    otp_sent_at      TIMESTAMPTZ,
    otp_resends      INT NOT NULL DEFAULT 0,

    callback_url     TEXT NOT NULL DEFAULT '',
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_tx_api_key ON transactions(api_key_id);
CREATE INDEX idx_tx_created ON transactions(created_at);

-- Registro de correos enviados (auditoría simple)
CREATE TABLE email_log (
    id             BIGSERIAL PRIMARY KEY,
    transaction_id UUID REFERENCES transactions(id) ON DELETE SET NULL,
    to_email       TEXT NOT NULL,
    subject        TEXT NOT NULL,
    ok             BOOLEAN NOT NULL,
    error          TEXT NOT NULL DEFAULT '',
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);
