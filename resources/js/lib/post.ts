/** Post JSON to this site and read the JSON it answers with. For answers that shouldn't reload the page. */
export async function post<T>(url: string, body: object): Promise<T> {
    const token = /(?:^|; )XSRF-TOKEN=([^;]*)/.exec(document.cookie)?.[1] ?? '';
    const response = await fetch(url, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Accept: 'application/json', 'X-XSRF-TOKEN': decodeURIComponent(token) },
        body: JSON.stringify(body),
    }).catch(() => {
        throw new Error("Can't reach Vocab. Check your connection and try again.");
    });
    if (response.status === 401 || response.status === 419) throw new Error('Your session ended. Reload the page and log in.');
    if (!response.ok) throw new Error(`Vocab had a problem (error ${response.status}). Try again.`);
    return response.json();
}
