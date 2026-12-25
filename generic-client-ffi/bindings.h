#pragma once

#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>

#define mpclipboard_MAX_TEXT_LENGTH 255

typedef enum {
  MPCLIPBOARD_CONNECTIVITY_CONNECTING,
  MPCLIPBOARD_CONNECTIVITY_CONNECTED,
  MPCLIPBOARD_CONNECTIVITY_DISCONNECTED,
} mpclipboard_Connectivity;

typedef enum {
  MPCLIPBOARD_PUSH_RESULT_PUSHED,
  MPCLIPBOARD_PUSH_RESULT_DROPPED,
  MPCLIPBOARD_PUSH_RESULT_ERROR,
} mpclipboard_PushResult;

typedef struct mpclipboard_MPClipboard mpclipboard_MPClipboard;

#if defined(__ANDROID__)
typedef struct mpclipboard_Roots mpclipboard_Roots;
#endif

#if defined(__ANDROID__)
typedef struct {
  const uint8_t *ptr;
  size_t len;
} mpclipboard_BorrowedBytes;
#endif

typedef struct {
  const char *ptr;
  size_t len;
} mpclipboard_BorrowedString;

typedef struct {
  bool error;
  bool has_connectivity;
  mpclipboard_Connectivity connectivity;
  size_t text_len;
  uint8_t text[mpclipboard_MAX_TEXT_LENGTH];
} mpclipboard_Output;

#if defined(__ANDROID__)
mpclipboard_Roots *mpclipboard_roots_new(void);
#endif

#if defined(__ANDROID__)
void mpclipboard_roots_add(mpclipboard_Roots *roots, mpclipboard_BorrowedBytes der);
#endif

#if defined(__ANDROID__)
mpclipboard_MPClipboard *mpclipboard_new_inline_with_roots(mpclipboard_BorrowedString url,
                                                           mpclipboard_BorrowedString token,
                                                           mpclipboard_BorrowedString id,
                                                           mpclipboard_Roots *roots);
#endif

#if (defined(__gnu_linux__) || defined(__APPLE__))
mpclipboard_MPClipboard *mpclipboard_new_from_file(void);
#endif

int32_t mpclipboard_get_fd(const mpclipboard_MPClipboard *mpclipboard);

mpclipboard_Output mpclipboard_read(mpclipboard_MPClipboard *mpclipboard);

mpclipboard_PushResult mpclipboard_push_text(mpclipboard_MPClipboard *mpclipboard,
                                             mpclipboard_BorrowedString text);

void mpclipboard_drop(mpclipboard_MPClipboard *mpclipboard);
