package io.github.ahmadfirmasnyah.unifake;

import com.sun.jna.IntegerType;
import com.sun.jna.Library;
import com.sun.jna.Native;
import com.sun.jna.Pointer;

interface NativeBridge extends Library {
    Pointer unifake_version();
    Pointer unifake_last_error();
    Pointer unifake_generate_json(long seed, String locale, String field, SizeT count);
    Pointer unifake_unique_names_shard_json(
            long seed, String locale, int gender, SizeT shardIndex, SizeT shardCount);
    long unifake_state_new(long seed, String locale);
    Pointer unifake_state_generate(long handle, String field, SizeT count);
    int unifake_state_seed(long handle, long seed);
    int unifake_state_free(long handle);
    void unifake_string_free(Pointer value);

    /** JNA value type that matches the native width of C size_t. */
    final class SizeT extends IntegerType {
        private static final long serialVersionUID = 1L;

        public SizeT() {
            this(0);
        }

        SizeT(int value) {
            super(Native.SIZE_T_SIZE, value, true);
        }
    }
}
