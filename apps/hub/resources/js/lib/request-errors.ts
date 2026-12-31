export type RequestErrorRecovery = 'retry' | 'refresh' | 'none';
export type Translator = (key: string) => string;

export type MappedRequestError = {
    message: string;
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
    label: string;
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
 * Maps a `RequestError` (or network/unknown error) to a message key and a safe recovery mode.
 */
export function mapRequestError(error: unknown, options: RequestErrorOptions = {}): MappedRequestError {
    const status = requestErrorStatus(error);
    const uncertain = Boolean(options.uncertainDelivery);

    let mapped: MappedRequestError;

    if (status === 401 || status === 419) {
        mapped = {
            message: 'common.requestErrors.sessionExpired',
            recovery: 'refresh',
        };
    } else if (status === 403) {
        mapped = {
            message: 'common.requestErrors.forbidden',
            recovery: 'none',
        };
    } else if (status === 404) {
        mapped = {
            message: 'common.requestErrors.notFound',
            recovery: 'refresh',
        };
    } else if (status === 409) {
        mapped = {
            message: 'common.requestErrors.conflict',
            recovery: 'refresh',
        };
    } else if (status === 422) {
        mapped = {
            message: 'common.requestErrors.validation',
            recovery: 'none',
        };
    } else if (status === 429) {
        mapped = {
            message: 'common.requestErrors.rateLimited',
            recovery: 'retry',
        };
    } else if (status !== null && status >= 500 && status <= 599) {
        if (status === 503) {
            mapped = uncertain
                ? {
                      message: 'common.requestErrors.unavailableUncertain',
                      recovery: 'refresh',
                  }
                : {
                      message: 'common.requestErrors.unavailable',
                      recovery: 'retry',
                  };
        } else {
            mapped = uncertain
                ? {
                      message: 'common.requestErrors.serverUncertain',
                      recovery: 'refresh',
                  }
                : {
                      message: 'common.requestErrors.server',
                      recovery: 'retry',
                  };
        }
    } else if (status === null) {
        mapped = uncertain
            ? {
                  message: 'common.requestErrors.networkUncertain',
                  recovery: 'refresh',
              }
            : {
                  message: 'common.requestErrors.network',
                  recovery: 'retry',
              };
    } else {
        mapped = {
            message: uncertain ? 'common.requestErrors.unknownUncertain' : 'common.requestErrors.unknown',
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
 * Formats a mapped request error using the provided vue-i18n translator.
 */
export function formatRequestError(
    error: unknown,
    translate: Translator,
    options: RequestErrorOptions = {},
): FormattedRequestError {
    const mapped = mapRequestError(error, options);
    return {
        message: translate(mapped.message),
        recovery: mapped.recovery,
    };
}

/**
 * Returns localized recovery actions for the global Inertia `Error.vue` page.
 */
export function errorPageActions(status: number, signedIn: boolean, canGoBack: boolean): ErrorPageAction[] {
    const homeAction: ErrorPageAction = signedIn
        ? { kind: 'link', href: '/', label: 'common.errorActions.dashboard', primary: true }
        : { kind: 'link', href: '/login', label: 'common.errorActions.signIn', primary: true };

    if (status === 401 || status === 419) {
        return [{ kind: 'link', href: '/login', label: 'common.errorActions.signIn', primary: true }];
    }

    if (status === 403 || status === 404) {
        const actions: ErrorPageAction[] = [homeAction];
        if (canGoBack) {
            actions.push({ kind: 'back', label: 'common.errorActions.back', primary: false });
        }
        return actions;
    }

    if (status >= 500 && status <= 599) {
        return [
            { kind: 'reload', label: 'common.errorActions.tryAgain', primary: true },
            { ...homeAction, primary: false },
        ];
    }

    return [homeAction];
}
