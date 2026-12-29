/** The library's limits, as the server enforces them. */
export const imageTypes = ['image/jpeg', 'image/png'];
export const maxImageBytes = 5 * 1024 * 1024;

export type LibraryImage = {
    id: string;
    name: string;
    visibility: 'private' | 'workspace';
    author: string;
    mine: boolean;
    provider: string | null;
    credit_name: string | null;
    credit_url: string | null;
};

export type LibraryPage = { files: LibraryImage[]; next_cursor: string | null };

export type StockPhoto = {
    id: string;
    description: string | null;
    thumb: string;
    width: number;
    height: number;
    color: string | null;
    credit_name: string;
    credit_url: string;
};

export class UploadError extends Error {}

/** Images from a drop, a paste or a file input; anything else is left out. */
export function imageFiles(files: Iterable<File> | null | undefined): File[] {
    return Array.from(files ?? []).filter((file) => imageTypes.includes(file.type));
}

/** Uploads `file` to the library at `path` and returns the new image's id. */
export async function uploadImage(path: string, csrf: string, file: File): Promise<string> {
    if (!imageTypes.includes(file.type) || file.size > maxImageBytes) throw new UploadError();
    const data = new FormData();
    data.append('image', file);
    const response = await fetch(path, {
        method: 'POST',
        headers: { Accept: 'application/json', 'X-CSRF-TOKEN': csrf },
        body: data,
    });
    if (!response.ok) throw new UploadError();
    const { id } = (await response.json()) as { id: string };
    return id;
}
