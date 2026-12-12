-- Core Schema Migration
-- Creates users, items, orders, and order_items tables

-- Users table
CREATE TABLE users (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email           VARCHAR(255) NOT NULL UNIQUE,
    email_verified  BOOLEAN NOT NULL DEFAULT FALSE,
    password_hash   VARCHAR(255) NOT NULL,
    display_name    VARCHAR(100) NOT NULL,
    avatar_url      VARCHAR(500),
    role            user_role NOT NULL DEFAULT 'member',
    status          user_status NOT NULL DEFAULT 'active',
    last_login_at   TIMESTAMPTZ,
    login_attempts  SMALLINT NOT NULL DEFAULT 0,
    locked_until    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at      TIMESTAMPTZ
);

CREATE TYPE user_role AS ENUM ('owner', 'admin', 'staff', 'member');
CREATE TYPE user_status AS ENUM ('active', 'suspended', 'banned');

CREATE INDEX idx_users_email ON users(email) WHERE deleted_at IS NULL;
CREATE INDEX idx_users_role_status ON users(role, status) WHERE deleted_at IS NULL;

COMMENT ON TABLE users IS 'Platform users. Only ONE owner exists. Members are customers.';
COMMENT ON COLUMN users.role IS 'owner=platform owner (singleton), admin=full access, staff=limited admin, member=customer';
COMMENT ON COLUMN users.login_attempts IS 'Failed login counter for brute-force protection';
COMMENT ON COLUMN users.locked_until IS 'Account locked until this timestamp (brute-force protection)';

-- Items table
CREATE TABLE items (
    id                      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sku                     VARCHAR(50) NOT NULL UNIQUE,
    name                    VARCHAR(200) NOT NULL,
    slug                    VARCHAR(220) NOT NULL UNIQUE,
    description             TEXT NOT NULL,
    short_description       VARCHAR(500),
    price_cents             BIGINT NOT NULL CHECK (price_cents >= 0),
    currency                CHAR(3) NOT NULL DEFAULT 'USD',
    stock_quantity          INTEGER NOT NULL DEFAULT 0 CHECK (stock_quantity >= 0),
    low_stock_threshold     INTEGER NOT NULL DEFAULT 5,
    status                  item_status NOT NULL DEFAULT 'draft',
    visibility              item_visibility NOT NULL DEFAULT 'public',
    featured                BOOLEAN NOT NULL DEFAULT FALSE,
    sort_order              INTEGER NOT NULL DEFAULT 0,
    metadata                JSONB NOT NULL DEFAULT '{}',
    published_at            TIMESTAMPTZ,
    created_by              UUID NOT NULL REFERENCES users(id),
    updated_by              UUID NOT NULL REFERENCES users(id),
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at              TIMESTAMPTZ
);

CREATE TYPE item_status AS ENUM ('draft', 'published', 'archived', 'out_of_stock');
CREATE TYPE item_visibility AS ENUM ('public', 'unlisted', 'private');

CREATE INDEX idx_items_status_visibility ON items(status, visibility) WHERE deleted_at IS NULL;
CREATE INDEX idx_items_featured ON items(featured) WHERE featured AND deleted_at IS NULL;
CREATE INDEX idx_items_slug ON items(slug) WHERE deleted_at IS NULL;
CREATE INDEX idx_items_created_by ON items(created_by) WHERE deleted_at IS NULL;

COMMENT ON TABLE items IS 'Products/goods. ONLY platform owner can create/modify (enforced by API).';
COMMENT ON COLUMN items.sku IS 'Owner-defined stock keeping unit, unique';
COMMENT ON COLUMN items.price_cents IS 'Price in minor currency units (cents) to avoid float errors';
COMMENT ON COLUMN items.metadata IS 'Flexible JSON: tags, specifications, variants, SEO data';
COMMENT ON COLUMN items.created_by IS 'Always the platform owner (role=owner)';

-- Item images table
CREATE TABLE item_images (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    item_id         UUID NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    url             VARCHAR(500) NOT NULL,
    alt_text        VARCHAR(200),
    sort_order      INTEGER NOT NULL DEFAULT 0,
    is_primary      BOOLEAN NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX idx_item_images_primary ON item_images(item_id) WHERE is_primary;
CREATE INDEX idx_item_images_item_id ON item_images(item_id);

COMMENT ON TABLE item_images IS 'Product images. First image (is_primary) used as thumbnail.';

-- Orders table
CREATE TABLE orders (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_number        VARCHAR(20) NOT NULL UNIQUE,
    user_id             UUID NOT NULL REFERENCES users(id),
    status              order_status NOT NULL DEFAULT 'pending',
    subtotal_cents      BIGINT NOT NULL CHECK (subtotal_cents >= 0),
    tax_cents           BIGINT NOT NULL DEFAULT 0 CHECK (tax_cents >= 0),
    shipping_cents      BIGINT NOT NULL DEFAULT 0 CHECK (shipping_cents >= 0),
    total_cents         BIGINT NOT NULL CHECK (total_cents >= 0),
    currency            CHAR(3) NOT NULL DEFAULT 'USD',
    shipping_address    JSONB NOT NULL,
    billing_address     JSONB NOT NULL,
    notes               TEXT,
    placed_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    confirmed_at        TIMESTAMPTZ,
    shipped_at          TIMESTAMPTZ,
    delivered_at        TIMESTAMPTZ,
    cancelled_at        TIMESTAMPTZ,
    cancel_reason       VARCHAR(500),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TYPE order_status AS ENUM ('pending', 'confirmed', 'processing', 'shipped', 'delivered', 'cancelled', 'refunded');

CREATE INDEX idx_orders_user_status ON orders(user_id, status);
CREATE INDEX idx_orders_order_number ON orders(order_number);
CREATE INDEX idx_orders_placed_at ON orders(placed_at DESC);

COMMENT ON TABLE orders IS 'Customer orders. Created by members (customers).';

-- Order items table
CREATE TABLE order_items (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id            UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    item_id             UUID NOT NULL REFERENCES items(id),
    item_sku            VARCHAR(50) NOT NULL,
    item_name           VARCHAR(200) NOT NULL,
    unit_price_cents    BIGINT NOT NULL CHECK (unit_price_cents >= 0),
    quantity            INTEGER NOT NULL CHECK (quantity > 0),
    total_cents         BIGINT NOT NULL CHECK (total_cents >= 0),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_order_items_order_id ON order_items(order_id);
CREATE INDEX idx_order_items_item_id ON order_items(item_id);

COMMENT ON TABLE order_items IS 'Order line items. Prices/name snapshot at purchase time.';

-- Trigger to update updated_at timestamp
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_users_updated_at BEFORE UPDATE ON users FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_items_updated_at BEFORE UPDATE ON items FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_orders_updated_at BEFORE UPDATE ON orders FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();