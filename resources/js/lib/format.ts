export const initials = (name: string) =>
    name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0].toUpperCase())
        .join('');

export const date = (value: string) => new Date(value).toLocaleDateString(undefined, { dateStyle: 'medium' });
