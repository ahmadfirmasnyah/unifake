package io.github.ahmadfirmasnyah.unifake;

/** Selects the locale-specific name pool used by UniFake. */
public enum Gender {
    /** Male names. */
    MALE(0, "unique_names_male"),
    /** Female names. */
    FEMALE(1, "unique_names_female");

    final int nativeCode;
    final String uniqueField;

    Gender(int nativeCode, String uniqueField) {
        this.nativeCode = nativeCode;
        this.uniqueField = uniqueField;
    }
}
