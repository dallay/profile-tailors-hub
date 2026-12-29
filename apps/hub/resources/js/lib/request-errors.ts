export type RequestErrorRecovery = 'retry' | 'refresh' | 'none';
export type BilingualText = readonly [string, string];
export type Translator = (en: string, es: string) => string;

export type MappedRequestError = {
    message: BilingualText;
    recovery: RequestErrorRecovery;
};

export type FormattedRequestError = {
    message: string;
    recovery: RequestErrorRecovery;
};

export type RequestErrorOptions = {
    /** Per-status overrides for domain-specific copy or recovery behavior. */
    overrides?: Partial<Record<number, Partial<MappedRequestError>>>;
    /**
     * When true, 5xx and network failures use `refresh` instead of `retry` so callers do not
     * blindly duplicate an operation whose server or provider delivery outcome is unknown.
     */
    uncertainDelivery?: boolean;
};

export type ErrorPageActionKind = 'link' | 'back' | 'reload';

export type ErrorPageAction = {
    kind: ErrorPageActionKind;
    label: BilingualText;
    primary: boolean;
    href?: string;
};

function requestErrorStatus(error: unknown): number | null {
    if (
        typeof error === 'object' &&
        error !== null &&
        'status' in error &&
        typeof (error as { status: unknown }).status === 'number' &&
        Number.isFinite((error as { status: number }).status)
    ) {
        return (error as { status: number }).status;
    }
    return null;
}

/**
 * Maps a `RequestError` (or network/unknown error) to bilingual copy and a safe recovery mode.
 */
export function mapRequestError(error: unknown, options: RequestErrorOptions = {}): MappedRequestError {
    const status = requestErrorStatus(error);
    const uncertain = Boolean(options.uncertainDelivery);

    let mapped: MappedRequestError;

    if (status === 401 || status === 419) {
        mapped = {
            message: [
                'Your session has expired. Refresh or sign in again to continue.',
                'Tu sesión venció. Actualiza o inicia sesión de nuevo para continuar.',
            ],
            recovery: 'refresh',
        };
    } else if (status === 403) {
        mapped = {
            message: [
                'You do not have permission to perform this action.',
                'No tienes permiso para realizar esta acción.',
            ],
            recovery: 'none',
        };
    } else if (status === 404) {
        mapped = {
            message: [
                'This item is no longer available. Refresh to see the latest state.',
                'Este elemento ya no está disponible. Actualiza para ver el estado más reciente.',
            ],
            recovery: 'refresh',
        };
    } else if (status === 409) {
        mapped = {
            message: [
                'This item changed since you loaded it. Refresh before trying again.',
                'Este elemento cambió desde que lo cargaste. Actualiza antes de volver a intentarlo.',
            ],
            recovery: 'refresh',
        };
    } else if (status === 422) {
        mapped = {
            message: [
                'Check the details you entered and try again.',
                'Revisa los datos que ingresaste e inténtalo de nuevo.',
            ],
            recovery: 'none',
        };
    } else if (status === 429) {
        mapped = {
            message: [
                'Too many requests. Please wait a moment and try again.',
                'Demasiadas solicitudes. Espera un momento e inténtalo de nuevo.',
            ],
            recovery: 'retry',
        };
    } else if (status !== null && status >= 500 && status <= 599) {
        if (status === 503) {
            mapped = uncertain
                ? {
                      message: [
                          'This service is temporarily unavailable. Refresh to check whether the change went through.',
                          'Este servicio no está disponible temporalmente. Actualiza para comprobar si el cambio se aplicó.',
                      ],
                      recovery: 'refresh',
                  }
                : {
                      message: [
                          'This service is temporarily unavailable. Try again shortly.',
                          'Este servicio no está disponible temporalmente. Inténtalo de nuevo en un momento.',
                      ],
                      recovery: 'retry',
                  };
        } else {
            mapped = uncertain
                ? {
                      message: [
                          'Could not confirm the change because of a server error. Refresh before retrying.',
                          'No se pudo confirmar el cambio por un error del servidor. Actualiza antes de reintentar.',
                      ],
                      recovery: 'refresh',
                  }
                : {
                      message: [
                          'Something went wrong on the server. Try again shortly.',
                          'Ocurrió un error en el servidor. Inténtalo de nuevo en un momento.',
                      ],
                      recovery: 'retry',
                  };
        }
    } else if (status === null) {
        mapped = uncertain
            ? {
                  message: [
                      'Could not reach the server to confirm the change. Refresh before retrying.',
                      'No se pudo conectar con el servidor para confirmar el cambio. Actualiza antes de reintentar.',
                  ],
                  recovery: 'refresh',
              }
            : {
                  message: [
                      'Could not reach the server. Check your connection and try again.',
                      'No se pudo conectar con el servidor. Revisa tu conexión e inténtalo de nuevo.',
                  ],
                  recovery: 'retry',
              };
    } else {
        mapped = {
            message: uncertain
                ? [
                      'Could not confirm the change. Refresh before retrying.',
                      'No se pudo confirmar el cambio. Actualiza antes de reintentar.',
                  ]
                : [
                      'The request could not be completed. Try again.',
                      'No se pudo completar la solicitud. Inténtalo de nuevo.',
                  ],
            recovery: uncertain ? 'refresh' : 'retry',
        };
    }

    const override = status !== null ? options.overrides?.[status] : undefined;
    if (!override) return mapped;
    return {
        message: override.message ?? mapped.message,
        recovery: override.recovery ?? mapped.recovery,
    };
}

/**
 * Formats a mapped request error using the provided translator (`t(en, es)`).
 */
export function formatRequestError(
    error: unknown,
    translate: Translator,
    options: RequestErrorOptions = {},
): FormattedRequestError {
    const mapped = mapRequestError(error, options);
    return {
        message: translate(mapped.message[0], mapped.message[1]),
        recovery: mapped.recovery,
    };
}

/**
 * Returns localized recovery actions for the global Inertia `Error.vue` page.
 */
export function errorPageActions(status: number, signedIn: boolean, canGoBack: boolean): ErrorPageAction[] {
    const homeAction: ErrorPageAction = signedIn
        ? { kind: 'link', href: '/', label: ['Go to dashboard', 'Ir al panel'], primary: true }
        : { kind: 'link', href: '/login', label: ['Sign in', 'Iniciar sesión'], primary: true };

    if (status === 401 || status === 419) {
        return [{ kind: 'link', href: '/login', label: ['Sign in', 'Iniciar sesión'], primary: true }];
    }

    if (status === 403 || status === 404) {
        const actions: ErrorPageAction[] = [homeAction];
        if (canGoBack) {
            actions.push({ kind: 'back', label: ['Go back', 'Volver'], primary: false });
        }
        return actions;
    }

    if (status >= 500 && status <= 599) {
        return [
            { kind: 'reload', label: ['Try again', 'Intentar de nuevo'], primary: true },
            { ...homeAction, primary: false },
        ];
    }

    return [homeAction];
}
