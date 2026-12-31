# AdminAuditLogsApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**adminAuditLogsActions**](AdminAuditLogsApi.md#adminAuditLogsActions) | **GET** /orgs/{orgId}/api/v1/admin/audit-logs/actions | List the distinct audit action types recorded for the organization |
| [**adminAuditLogsExport**](AdminAuditLogsApi.md#adminAuditLogsExport) | **GET** /orgs/{orgId}/api/v1/admin/audit-logs/export | Export audit logs as CSV (default) or JSON |
| [**adminAuditLogsGet**](AdminAuditLogsApi.md#adminAuditLogsGet) | **GET** /orgs/{orgId}/api/v1/admin/audit-logs/{logId} | Get an audit log entry |
| [**adminAuditLogsList**](AdminAuditLogsApi.md#adminAuditLogsList) | **GET** /orgs/{orgId}/api/v1/admin/audit-logs | List audit log entries |
| [**adminAuditLogsRetention**](AdminAuditLogsApi.md#adminAuditLogsRetention) | **GET** /orgs/{orgId}/api/v1/admin/audit-logs/retention | Get audit log retention settings |
| [**adminAuditLogsStats**](AdminAuditLogsApi.md#adminAuditLogsStats) | **GET** /orgs/{orgId}/api/v1/admin/audit-logs/stats | Audit log statistics for a period (default: last 30 days) |
| [**patchAdminAuditLogsRetentionUpdate**](AdminAuditLogsApi.md#patchAdminAuditLogsRetentionUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/audit-logs/retention | Update audit log retention settings |
| [**putAdminAuditLogsRetentionUpdate**](AdminAuditLogsApi.md#putAdminAuditLogsRetentionUpdate) | **PUT** /orgs/{orgId}/api/v1/admin/audit-logs/retention | Update audit log retention settings |


<a id="adminAuditLogsActions"></a>
# **adminAuditLogsActions**
> AdminAuditLogsActionsResponse adminAuditLogsActions(orgId)

List the distinct audit action types recorded for the organization

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAuditLogsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure API key authorization: ApiKeyAuth
    ApiKeyAuth ApiKeyAuth = (ApiKeyAuth) defaultClient.getAuthentication("ApiKeyAuth");
    ApiKeyAuth.setApiKey("YOUR API KEY");
    // Uncomment the following line to set a prefix for the API key, e.g. "Token" (defaults to null)
    //ApiKeyAuth.setApiKeyPrefix("Token");

    // Configure HTTP bearer authorization: BearerAuth
    HttpBearerAuth BearerAuth = (HttpBearerAuth) defaultClient.getAuthentication("BearerAuth");
    BearerAuth.setBearerToken("BEARER TOKEN");

    AdminAuditLogsApi apiInstance = new AdminAuditLogsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      AdminAuditLogsActionsResponse result = apiInstance.adminAuditLogsActions(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAuditLogsApi#adminAuditLogsActions");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

[**AdminAuditLogsActionsResponse**](AdminAuditLogsActionsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Action names |  -  |

<a id="adminAuditLogsExport"></a>
# **adminAuditLogsExport**
> String adminAuditLogsExport(orgId, format, eventType, action, actorId, targetType, targetId, severity, status, errorCode, ipAddress, search, traceId, from, to)

Export audit logs as CSV (default) or JSON

Needs &#x60;audit.export&#x60; and &#x60;audit.view&#x60;, as the export on the portal&#39;s audit log page does.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAuditLogsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure API key authorization: ApiKeyAuth
    ApiKeyAuth ApiKeyAuth = (ApiKeyAuth) defaultClient.getAuthentication("ApiKeyAuth");
    ApiKeyAuth.setApiKey("YOUR API KEY");
    // Uncomment the following line to set a prefix for the API key, e.g. "Token" (defaults to null)
    //ApiKeyAuth.setApiKeyPrefix("Token");

    // Configure HTTP bearer authorization: BearerAuth
    HttpBearerAuth BearerAuth = (HttpBearerAuth) defaultClient.getAuthentication("BearerAuth");
    BearerAuth.setBearerToken("BEARER TOKEN");

    AdminAuditLogsApi apiInstance = new AdminAuditLogsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String format = "csv"; // String | csv (default) or json.
    String eventType = "eventType_example"; // String | Exact event type, for example user.login.
    String action = "action_example"; // String | The short verb of the event (as GET /audit-logs/actions lists them).
    String actorId = "actorId_example"; // String | Who acted: a user, API key or agent id. Also accepted as userId.
    String targetType = "targetType_example"; // String | Kind of the subject of the event. Also accepted as resourceType.
    String targetId = "targetId_example"; // String | The subject of the event, for example the user of a login.failed entry.
    String severity = "debug"; // String | 
    String status = "success"; // String | Result of the event.
    String errorCode = "errorCode_example"; // String | Exact cause code of a refused request, for example redirect_uri_mismatch.
    String ipAddress = "ipAddress_example"; // String | 
    String search = "search_example"; // String | Text in the message, error message, event type, actor id or name, target name, client id, trace ID, or the audit_id of an Ask API answer.
    String traceId = "traceId_example"; // String | Entries written by requests of this W3C trace (the 32 hex characters of a traceparent header).
    OffsetDateTime from = OffsetDateTime.now(); // OffsetDateTime | Entries at or after this time (ISO 8601). A value that is not a date answers 400. Also accepted as startDate.
    OffsetDateTime to = OffsetDateTime.now(); // OffsetDateTime | Entries at or before this time (ISO 8601). A value that is not a date answers 400. Also accepted as endDate.
    try {
      String result = apiInstance.adminAuditLogsExport(orgId, format, eventType, action, actorId, targetType, targetId, severity, status, errorCode, ipAddress, search, traceId, from, to);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAuditLogsApi#adminAuditLogsExport");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **format** | **String**| csv (default) or json. | [optional] [default to csv] [enum: csv, json] |
| **eventType** | **String**| Exact event type, for example user.login. | [optional] |
| **action** | **String**| The short verb of the event (as GET /audit-logs/actions lists them). | [optional] |
| **actorId** | **String**| Who acted: a user, API key or agent id. Also accepted as userId. | [optional] |
| **targetType** | **String**| Kind of the subject of the event. Also accepted as resourceType. | [optional] |
| **targetId** | **String**| The subject of the event, for example the user of a login.failed entry. | [optional] |
| **severity** | **String**|  | [optional] [enum: debug, info, notice, warning, error, critical] |
| **status** | **String**| Result of the event. | [optional] [enum: success, failure, pending, partial] |
| **errorCode** | **String**| Exact cause code of a refused request, for example redirect_uri_mismatch. | [optional] |
| **ipAddress** | **String**|  | [optional] |
| **search** | **String**| Text in the message, error message, event type, actor id or name, target name, client id, trace ID, or the audit_id of an Ask API answer. | [optional] |
| **traceId** | **String**| Entries written by requests of this W3C trace (the 32 hex characters of a traceparent header). | [optional] |
| **from** | **OffsetDateTime**| Entries at or after this time (ISO 8601). A value that is not a date answers 400. Also accepted as startDate. | [optional] |
| **to** | **OffsetDateTime**| Entries at or before this time (ISO 8601). A value that is not a date answers 400. Also accepted as endDate. | [optional] |

### Return type

**String**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: text/csv, application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Download (Content-Disposition: attachment). JSON when ?format&#x3D;json, otherwise CSV; at most 10000 rows, the newest first. When more entries match, &#x60;X-Export-Truncated&#x60; is &#x60;true&#x60;, &#x60;meta.truncated&#x60; is true (JSON) and the file name ends in &#x60;_newest_10000_only&#x60;. |  * X-Export-Truncated - &#x60;true&#x60; when older entries match too and are not in the file. <br>  |

<a id="adminAuditLogsGet"></a>
# **adminAuditLogsGet**
> AdminAuditLogsGetResponse adminAuditLogsGet(orgId, logId)

Get an audit log entry

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAuditLogsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure API key authorization: ApiKeyAuth
    ApiKeyAuth ApiKeyAuth = (ApiKeyAuth) defaultClient.getAuthentication("ApiKeyAuth");
    ApiKeyAuth.setApiKey("YOUR API KEY");
    // Uncomment the following line to set a prefix for the API key, e.g. "Token" (defaults to null)
    //ApiKeyAuth.setApiKeyPrefix("Token");

    // Configure HTTP bearer authorization: BearerAuth
    HttpBearerAuth BearerAuth = (HttpBearerAuth) defaultClient.getAuthentication("BearerAuth");
    BearerAuth.setBearerToken("BEARER TOKEN");

    AdminAuditLogsApi apiInstance = new AdminAuditLogsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String logId = "logId_example"; // String | 
    try {
      AdminAuditLogsGetResponse result = apiInstance.adminAuditLogsGet(orgId, logId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAuditLogsApi#adminAuditLogsGet");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **logId** | **String**|  | |

### Return type

[**AdminAuditLogsGetResponse**](AdminAuditLogsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Audit log entry (detailed) |  -  |
| **404** | Audit log not found |  -  |

<a id="adminAuditLogsList"></a>
# **adminAuditLogsList**
> AdminAuditLogsListResponse adminAuditLogsList(orgId, page, limit, eventType, action, actorId, targetType, targetId, severity, status, errorCode, ipAddress, search, traceId, from, to)

List audit log entries

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAuditLogsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure API key authorization: ApiKeyAuth
    ApiKeyAuth ApiKeyAuth = (ApiKeyAuth) defaultClient.getAuthentication("ApiKeyAuth");
    ApiKeyAuth.setApiKey("YOUR API KEY");
    // Uncomment the following line to set a prefix for the API key, e.g. "Token" (defaults to null)
    //ApiKeyAuth.setApiKeyPrefix("Token");

    // Configure HTTP bearer authorization: BearerAuth
    HttpBearerAuth BearerAuth = (HttpBearerAuth) defaultClient.getAuthentication("BearerAuth");
    BearerAuth.setBearerToken("BEARER TOKEN");

    AdminAuditLogsApi apiInstance = new AdminAuditLogsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    Integer page = 1; // Integer | 
    Integer limit = 25; // Integer | 
    String eventType = "eventType_example"; // String | Exact event type, for example user.login.
    String action = "action_example"; // String | The short verb of the event (as GET /audit-logs/actions lists them).
    String actorId = "actorId_example"; // String | Who acted: a user, API key or agent id. Also accepted as userId.
    String targetType = "targetType_example"; // String | Kind of the subject of the event. Also accepted as resourceType.
    String targetId = "targetId_example"; // String | The subject of the event, for example the user of a login.failed entry.
    String severity = "debug"; // String | 
    String status = "success"; // String | Result of the event.
    String errorCode = "errorCode_example"; // String | Exact cause code of a refused request, for example redirect_uri_mismatch.
    String ipAddress = "ipAddress_example"; // String | 
    String search = "search_example"; // String | Text in the message, error message, event type, actor id or name, target name, client id, trace ID, or the audit_id of an Ask API answer.
    String traceId = "traceId_example"; // String | Entries written by requests of this W3C trace (the 32 hex characters of a traceparent header).
    OffsetDateTime from = OffsetDateTime.now(); // OffsetDateTime | Entries at or after this time (ISO 8601). A value that is not a date answers 400. Also accepted as startDate.
    OffsetDateTime to = OffsetDateTime.now(); // OffsetDateTime | Entries at or before this time (ISO 8601). A value that is not a date answers 400. Also accepted as endDate.
    try {
      AdminAuditLogsListResponse result = apiInstance.adminAuditLogsList(orgId, page, limit, eventType, action, actorId, targetType, targetId, severity, status, errorCode, ipAddress, search, traceId, from, to);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAuditLogsApi#adminAuditLogsList");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **page** | **Integer**|  | [optional] [default to 1] |
| **limit** | **Integer**|  | [optional] [default to 25] |
| **eventType** | **String**| Exact event type, for example user.login. | [optional] |
| **action** | **String**| The short verb of the event (as GET /audit-logs/actions lists them). | [optional] |
| **actorId** | **String**| Who acted: a user, API key or agent id. Also accepted as userId. | [optional] |
| **targetType** | **String**| Kind of the subject of the event. Also accepted as resourceType. | [optional] |
| **targetId** | **String**| The subject of the event, for example the user of a login.failed entry. | [optional] |
| **severity** | **String**|  | [optional] [enum: debug, info, notice, warning, error, critical] |
| **status** | **String**| Result of the event. | [optional] [enum: success, failure, pending, partial] |
| **errorCode** | **String**| Exact cause code of a refused request, for example redirect_uri_mismatch. | [optional] |
| **ipAddress** | **String**|  | [optional] |
| **search** | **String**| Text in the message, error message, event type, actor id or name, target name, client id, trace ID, or the audit_id of an Ask API answer. | [optional] |
| **traceId** | **String**| Entries written by requests of this W3C trace (the 32 hex characters of a traceparent header). | [optional] |
| **from** | **OffsetDateTime**| Entries at or after this time (ISO 8601). A value that is not a date answers 400. Also accepted as startDate. | [optional] |
| **to** | **OffsetDateTime**| Entries at or before this time (ISO 8601). A value that is not a date answers 400. Also accepted as endDate. | [optional] |

### Return type

[**AdminAuditLogsListResponse**](AdminAuditLogsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Audit log entries (summary fields only) |  -  |

<a id="adminAuditLogsRetention"></a>
# **adminAuditLogsRetention**
> AdminAuditLogsRetentionResponse adminAuditLogsRetention(orgId)

Get audit log retention settings

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAuditLogsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure API key authorization: ApiKeyAuth
    ApiKeyAuth ApiKeyAuth = (ApiKeyAuth) defaultClient.getAuthentication("ApiKeyAuth");
    ApiKeyAuth.setApiKey("YOUR API KEY");
    // Uncomment the following line to set a prefix for the API key, e.g. "Token" (defaults to null)
    //ApiKeyAuth.setApiKeyPrefix("Token");

    // Configure HTTP bearer authorization: BearerAuth
    HttpBearerAuth BearerAuth = (HttpBearerAuth) defaultClient.getAuthentication("BearerAuth");
    BearerAuth.setBearerToken("BEARER TOKEN");

    AdminAuditLogsApi apiInstance = new AdminAuditLogsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      AdminAuditLogsRetentionResponse result = apiInstance.adminAuditLogsRetention(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAuditLogsApi#adminAuditLogsRetention");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

[**AdminAuditLogsRetentionResponse**](AdminAuditLogsRetentionResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Retention settings |  -  |

<a id="adminAuditLogsStats"></a>
# **adminAuditLogsStats**
> AdminAuditLogsStatsResponse adminAuditLogsStats(orgId)

Audit log statistics for a period (default: last 30 days)

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAuditLogsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure API key authorization: ApiKeyAuth
    ApiKeyAuth ApiKeyAuth = (ApiKeyAuth) defaultClient.getAuthentication("ApiKeyAuth");
    ApiKeyAuth.setApiKey("YOUR API KEY");
    // Uncomment the following line to set a prefix for the API key, e.g. "Token" (defaults to null)
    //ApiKeyAuth.setApiKeyPrefix("Token");

    // Configure HTTP bearer authorization: BearerAuth
    HttpBearerAuth BearerAuth = (HttpBearerAuth) defaultClient.getAuthentication("BearerAuth");
    BearerAuth.setBearerToken("BEARER TOKEN");

    AdminAuditLogsApi apiInstance = new AdminAuditLogsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      AdminAuditLogsStatsResponse result = apiInstance.adminAuditLogsStats(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAuditLogsApi#adminAuditLogsStats");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

[**AdminAuditLogsStatsResponse**](AdminAuditLogsStatsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Statistics |  -  |

<a id="patchAdminAuditLogsRetentionUpdate"></a>
# **patchAdminAuditLogsRetentionUpdate**
> AdminAuditLogsRetentionResponse patchAdminAuditLogsRetentionUpdate(orgId, putAdminAuditLogsRetentionUpdateRequest)

Update audit log retention settings

Needs &#x60;settings.manage&#x60; and &#x60;gdpr.manage&#x60;, as the GDPR settings page in the portal does.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAuditLogsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure API key authorization: ApiKeyAuth
    ApiKeyAuth ApiKeyAuth = (ApiKeyAuth) defaultClient.getAuthentication("ApiKeyAuth");
    ApiKeyAuth.setApiKey("YOUR API KEY");
    // Uncomment the following line to set a prefix for the API key, e.g. "Token" (defaults to null)
    //ApiKeyAuth.setApiKeyPrefix("Token");

    // Configure HTTP bearer authorization: BearerAuth
    HttpBearerAuth BearerAuth = (HttpBearerAuth) defaultClient.getAuthentication("BearerAuth");
    BearerAuth.setBearerToken("BEARER TOKEN");

    AdminAuditLogsApi apiInstance = new AdminAuditLogsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    PutAdminAuditLogsRetentionUpdateRequest putAdminAuditLogsRetentionUpdateRequest = new PutAdminAuditLogsRetentionUpdateRequest(); // PutAdminAuditLogsRetentionUpdateRequest | 
    try {
      AdminAuditLogsRetentionResponse result = apiInstance.patchAdminAuditLogsRetentionUpdate(orgId, putAdminAuditLogsRetentionUpdateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAuditLogsApi#patchAdminAuditLogsRetentionUpdate");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **putAdminAuditLogsRetentionUpdateRequest** | [**PutAdminAuditLogsRetentionUpdateRequest**](PutAdminAuditLogsRetentionUpdateRequest.md)|  | |

### Return type

[**AdminAuditLogsRetentionResponse**](AdminAuditLogsRetentionResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated retention settings |  -  |

<a id="putAdminAuditLogsRetentionUpdate"></a>
# **putAdminAuditLogsRetentionUpdate**
> AdminAuditLogsRetentionResponse putAdminAuditLogsRetentionUpdate(orgId, putAdminAuditLogsRetentionUpdateRequest)

Update audit log retention settings

Needs &#x60;settings.manage&#x60; and &#x60;gdpr.manage&#x60;, as the GDPR settings page in the portal does.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAuditLogsApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure API key authorization: ApiKeyAuth
    ApiKeyAuth ApiKeyAuth = (ApiKeyAuth) defaultClient.getAuthentication("ApiKeyAuth");
    ApiKeyAuth.setApiKey("YOUR API KEY");
    // Uncomment the following line to set a prefix for the API key, e.g. "Token" (defaults to null)
    //ApiKeyAuth.setApiKeyPrefix("Token");

    // Configure HTTP bearer authorization: BearerAuth
    HttpBearerAuth BearerAuth = (HttpBearerAuth) defaultClient.getAuthentication("BearerAuth");
    BearerAuth.setBearerToken("BEARER TOKEN");

    AdminAuditLogsApi apiInstance = new AdminAuditLogsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    PutAdminAuditLogsRetentionUpdateRequest putAdminAuditLogsRetentionUpdateRequest = new PutAdminAuditLogsRetentionUpdateRequest(); // PutAdminAuditLogsRetentionUpdateRequest | 
    try {
      AdminAuditLogsRetentionResponse result = apiInstance.putAdminAuditLogsRetentionUpdate(orgId, putAdminAuditLogsRetentionUpdateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAuditLogsApi#putAdminAuditLogsRetentionUpdate");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |
| **putAdminAuditLogsRetentionUpdateRequest** | [**PutAdminAuditLogsRetentionUpdateRequest**](PutAdminAuditLogsRetentionUpdateRequest.md)|  | |

### Return type

[**AdminAuditLogsRetentionResponse**](AdminAuditLogsRetentionResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated retention settings |  -  |

