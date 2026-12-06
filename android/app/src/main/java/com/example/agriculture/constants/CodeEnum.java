package com.example.agriculture.constants;

/**
 * Code/value constant shared with the API.
 *
 * Mirrors {@code NAME(code, "Value")} in api/src/constants/*.rs: the API stores and sends the
 * integer {@code code}; the app shows the {@code value}.
 */
public interface CodeEnum {
    int code();

    String value();

    /** Constant of {@code type} for an API code, or null. */
    static <E extends Enum<E> & CodeEnum> E fromCode(Class<E> type, int code) {
        for (E item : type.getEnumConstants()) {
            if (item.code() == code) return item;
        }
        return null;
    }

    /** Display value for an API code (the code itself if unknown). */
    static <E extends Enum<E> & CodeEnum> String value(Class<E> type, int code) {
        E item = fromCode(type, code);
        return item != null ? item.value() : String.valueOf(code);
    }
}
