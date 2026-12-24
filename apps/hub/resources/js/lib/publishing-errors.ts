/** Words for the error codes a publication can store, as [English, Spanish]. */
const errors: Record<string, readonly [string, string]> = {
    access_check: [
        'The Hub could not confirm access before sending. Nothing was published; queue it again.',
        'El Hub no pudo confirmar el acceso antes del envío. No se publicó nada; vuelve a ponerla en cola.',
    ],
    access_revoked: [
        'Access to this workspace ended before the post was sent. Nothing was published.',
        'El acceso a este espacio terminó antes del envío. No se publicó nada.',
    ],
    author_left: [
        'Its author left the workspace before it was sent. Nothing was published.',
        'Su autor dejó el espacio de trabajo antes del envío. No se publicó nada.',
    ],
    check_provider: [
        'The result is unknown. Check the network before sending it again.',
        'El resultado es desconocido. Revisa la red antes de volver a enviarla.',
    ],
    container: ['The network could not prepare the post.', 'La red no pudo preparar la publicación.'],
    disabled: ['Publishing to this network is not set up.', 'La publicación en esta red no está configurada.'],
    https_required: [
        'Images need the Hub to be served over HTTPS.',
        'Las imágenes requieren que el Hub se sirva por HTTPS.',
    ],
    image: ['The network did not accept the image.', 'La red no aceptó la imagen.'],
    rate_limit: ['The network limited how often you can post.', 'La red limitó la frecuencia de publicación.'],
    reconnect: [
        'The connection is no longer valid. Reconnect the channel.',
        'La conexión ya no es válida. Vuelve a conectar el canal.',
    ],
    rejected: ['The network rejected the post.', 'La red rechazó la publicación.'],
    target_changed: [
        'Delivery target changed; review and queue again.',
        'Cambió el destino; revisa y vuelve a poner en cola.',
    ],
};

export function deliveryError(code: string): readonly [string, string] | undefined {
    return Object.hasOwn(errors, code) ? errors[code] : undefined;
}
