#include <jni.h>
#include <stdint.h>
#include <stdlib.h>

#include "bindings.h"

#define FATAL(MESSAGE)                                                         \
  do {                                                                         \
    (*env)->FatalError(env, MESSAGE);                                          \
    abort();                                                                   \
  } while (0)

#define CHECK(CONDITION, MESSAGE)                                              \
  do {                                                                         \
    if (!(CONDITION))                                                          \
      FATAL(MESSAGE);                                                          \
  } while (0)

typedef struct {
  jbyteArray array;
  mpclipboard_BorrowedString str;
} bytes_t;

static bytes_t bytes_acquire(JNIEnv *env, jbyteArray array) {
  CHECK(array != NULL, "byte array argument must not be null");
  jbyte *ptr = (*env)->GetByteArrayElements(env, array, NULL);
  CHECK(ptr != NULL, "failed to access byte array");
  jsize len = (*env)->GetArrayLength(env, array);
  return (bytes_t){
      .array = array,
      .str = {.ptr = (const char *)ptr, .len = (size_t)len},
  };
}

static void bytes_release(JNIEnv *env, bytes_t bytes) {
  (*env)->ReleaseByteArrayElements(env, bytes.array, (jbyte *)bytes.str.ptr,
                                   JNI_ABORT);
}

static mpclipboard_Roots *new_roots(JNIEnv *env, jobjectArray array) {
  CHECK(array != NULL, "roots argument must not be null");
  mpclipboard_Roots *roots = mpclipboard_roots_new();
  jsize len = (*env)->GetArrayLength(env, array);
  for (jsize i = 0; i < len; i++) {
    jbyteArray root = (*env)->GetObjectArrayElement(env, array, i);
    bytes_t bytes = bytes_acquire(env, root);
    mpclipboard_roots_add(
        roots, (mpclipboard_BorrowedBytes){.ptr = (const uint8_t *)bytes.str.ptr,
                                           .len = bytes.str.len});
    bytes_release(env, bytes);
    (*env)->DeleteLocalRef(env, root);
  }
  return roots;
}

static jobject new_output(JNIEnv *env, jboolean has_connectivity,
                          jint connectivity, jbyteArray text) {
  jclass output_class =
      (*env)->FindClass(env, "dev/ibylich/mpclipboard/Output");
  CHECK(output_class != NULL, "failed to find dev.ibylich.mpclipboard.Output");
  jmethodID ctor = (*env)->GetMethodID(env, output_class, "<init>", "(ZI[B)V");
  CHECK(ctor != NULL, "failed to find Output constructor");
  return (*env)->NewObject(env, output_class, ctor, has_connectivity,
                           connectivity, text);
}

static jbyteArray new_jbytearray(JNIEnv *env, const mpclipboard_Output *output) {
  CHECK(output->text_len <= mpclipboard_MAX_TEXT_LENGTH,
        "clipboard text exceeds mpclipboard_MAX_TEXT_LENGTH");

  jbyteArray bytes = (*env)->NewByteArray(env, (jsize)output->text_len);
  CHECK(bytes != NULL, "failed to allocate Java byte array");
  (*env)->SetByteArrayRegion(env, bytes, 0, (jsize)output->text_len,
                             (const jbyte *)output->text);
  CHECK(!(*env)->ExceptionCheck(env),
        "failed to copy native text into Java array");
  return bytes;
}

#define CONSTANT(NAME, VALUE)                                                  \
  JNIEXPORT jint JNICALL Java_dev_ibylich_mpclipboard_MPClipboard_##NAME(              \
      [[maybe_unused]] JNIEnv *env, [[maybe_unused]] jclass clazz) {           \
    return VALUE;                                                              \
  }

CONSTANT(connectivityConnecting, MPCLIPBOARD_CONNECTIVITY_CONNECTING)
CONSTANT(connectivityConnected, MPCLIPBOARD_CONNECTIVITY_CONNECTED)
CONSTANT(connectivityDisconnected, MPCLIPBOARD_CONNECTIVITY_DISCONNECTED)

#undef CONSTANT

JNIEXPORT
jlong JNICALL Java_dev_ibylich_mpclipboard_MPClipboard_mpclipboard_1new_1inline_1with_1roots(
    JNIEnv *env, [[maybe_unused]] jclass clazz, jbyteArray uri,
    jbyteArray token, jbyteArray name, jobjectArray roots) {

  bytes_t uri_bytes = bytes_acquire(env, uri);
  bytes_t token_bytes = bytes_acquire(env, token);
  bytes_t name_bytes = bytes_acquire(env, name);

  mpclipboard_MPClipboard *mpclipboard =
      mpclipboard_new_inline_with_roots(uri_bytes.str, token_bytes.str,
                                        name_bytes.str, new_roots(env, roots));
  bytes_release(env, uri_bytes);
  bytes_release(env, token_bytes);
  bytes_release(env, name_bytes);

  return (jlong)(intptr_t)mpclipboard;
}

JNIEXPORT jint JNICALL Java_dev_ibylich_mpclipboard_MPClipboard_mpclipboard_1get_1fd(
    JNIEnv *env, [[maybe_unused]] jclass clazz, jlong mpclipboard_ptr) {
  mpclipboard_MPClipboard *mpclipboard =
      (mpclipboard_MPClipboard *)(intptr_t)mpclipboard_ptr;
  CHECK(mpclipboard != NULL, "mpclipboard pointer must not be null");
  return mpclipboard_get_fd(mpclipboard);
}

JNIEXPORT void JNICALL Java_dev_ibylich_mpclipboard_MPClipboard_mpclipboard_1drop(
    [[maybe_unused]] JNIEnv *env, [[maybe_unused]] jclass clazz,
    jlong mpclipboard_ptr) {
  mpclipboard_MPClipboard *mpclipboard =
      (mpclipboard_MPClipboard *)(intptr_t)mpclipboard_ptr;
  CHECK(mpclipboard != NULL, "mpclipboard pointer must not be null");
  mpclipboard_drop(mpclipboard);
}

JNIEXPORT jobject JNICALL Java_dev_ibylich_mpclipboard_MPClipboard_mpclipboard_1read(
    JNIEnv *env, [[maybe_unused]] jclass clazz, jlong mpclipboard_ptr) {
  mpclipboard_MPClipboard *mpclipboard =
      (mpclipboard_MPClipboard *)(intptr_t)mpclipboard_ptr;
  CHECK(mpclipboard != NULL, "mpclipboard pointer must not be null");
  mpclipboard_Output output = mpclipboard_read(mpclipboard);
  CHECK(!output.error, "mpclipboard_read failed");

  if (!output.has_connectivity && output.text_len == 0) {
    return NULL;
  }

  jbyteArray text = NULL;
  if (output.text_len != 0) {
    text = new_jbytearray(env, &output);
  }

  return new_output(env, output.has_connectivity ? JNI_TRUE : JNI_FALSE,
                    (jint)output.connectivity, text);
}

JNIEXPORT void JNICALL Java_dev_ibylich_mpclipboard_MPClipboard_mpclipboard_1push_1text(
    JNIEnv *env, [[maybe_unused]] jclass clazz, jlong mpclipboard_ptr,
    jbyteArray text) {

  mpclipboard_MPClipboard *mpclipboard =
      (mpclipboard_MPClipboard *)(intptr_t)mpclipboard_ptr;
  CHECK(mpclipboard != NULL, "mpclipboard pointer must not be null");
  bytes_t text_bytes = bytes_acquire(env, text);

  mpclipboard_PushResult push_result =
      mpclipboard_push_text(mpclipboard, text_bytes.str);
  bytes_release(env, text_bytes);

  switch (push_result) {
  case MPCLIPBOARD_PUSH_RESULT_PUSHED:
  case MPCLIPBOARD_PUSH_RESULT_DROPPED:
    return;
  case MPCLIPBOARD_PUSH_RESULT_ERROR:
    FATAL("mpclipboard_push_text failed");
  default:
    FATAL("mpclipboard_push_text returned unknown push result");
  }
}
