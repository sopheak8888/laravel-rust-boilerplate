export interface Role {
    id: number;
    name: string;
    permissions: string[];
    users_count?: number;
}

export interface User {
    id: number;
    name: string;
    email: string;
    role_id: number | null;
    role?: Role | null;
    created_at: string;
}

export interface PermissionOption {
    value: string;
    label: string;
}

export interface Paginated<T> {
    data: T[];
    prev_page_url: string | null;
    next_page_url: string | null;
    current_page: number;
    last_page: number;
    total: number;
}

export interface Auth {
    user: { id: number; name: string; email: string };
    permissions: string[];
}
