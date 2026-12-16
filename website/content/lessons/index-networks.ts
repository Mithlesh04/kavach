import type { LessonDoc } from "@/lib/chapter";
import { httpCallDoc, httpDoc, httpJsonDoc, httpServeDoc, httpSessionDoc } from "./networks-http";
import { httpCompressionDoc, httpCookiesDoc, httpCorsDoc, httpFilesDoc } from "./networks-http-answers";
import { httpAroundDoc, httpJarDoc, httpProxyDoc } from "./networks-http-client";
import { httpFormsDoc, httpUrlsDoc } from "./networks-http-forms";
import { httpEventSourceDoc, httpSocketsDoc, httpTestingDoc } from "./networks-http-live";
import { httpSafeDoc, httpServe3Doc } from "./networks-http-safe";

// The pages of Networks › HTTP, by address. Spread into the registry in
// index.ts, as index-stdlib.ts is.
export const httpLessons: Record<string, LessonDoc> = {
  "networks/http": httpDoc,
  "networks/http/calling-an-api": httpCallDoc,
  "networks/http/redirects-and-retries": httpAroundDoc,
  "networks/http/kept-cookies": httpJarDoc,
  "networks/http/proxies": httpProxyDoc,
  "networks/http/urls-in-parts": httpUrlsDoc,
  "networks/http/serving": httpServeDoc,
  "networks/http/forms": httpFormsDoc,
  "networks/http/serving-files": httpFilesDoc,
  "networks/http/compression-and-caching": httpCompressionDoc,
  "networks/http/cookies": httpCookiesDoc,
  "networks/http/cors": httpCorsDoc,
  "networks/http/testing-handlers": httpTestingDoc,
  "networks/http/json-over-http": httpJsonDoc,
  "networks/http/sessions": httpSessionDoc,
  "networks/http/websockets-and-events": httpSocketsDoc,
  "networks/http/reading-events": httpEventSourceDoc,
  "networks/http/safe-urls-and-headers": httpSafeDoc,
  "networks/http/serving-http-3": httpServe3Doc,
};
