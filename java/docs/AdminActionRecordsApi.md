# AdminActionRecordsApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**adminActionRecordsExport**](AdminActionRecordsApi.md#adminActionRecordsExport) | **GET** /orgs/{orgId}/api/v1/admin/action-records/export | Export the action records of one task or one trace as a signed file |
| [**adminActionRecordsGet**](AdminActionRecordsApi.md#adminActionRecordsGet) | **GET** /orgs/{orgId}/api/v1/admin/action-records/{recordId} | Get one action with the records that continue it |
| [**adminActionRecordsList**](AdminActionRecordsApi.md#adminActionRecordsList) | **GET** /orgs/{orgId}/api/v1/admin/action-records | List action records |


<a id="adminActionRecordsExport"></a>
# **adminActionRecordsExport**
> AdminActionRecordsExportResponse adminActionRecordsExport(orgId, taskId, traceId)

Export the action records of one task or one trace as a signed file

Returns a JSON file with the records in chain order, each with its own signature, a signed manifest that binds the set, and the public keys. The file verifies offline. Give taskId, traceId or both. At most 2,000 records; a larger selection is refused. The export is written to the audit log.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminActionRecordsApi;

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

    AdminActionRecordsApi apiInstance = new AdminActionRecordsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String taskId = "taskId_example"; // String | 
    String traceId = "traceId_example"; // String | 
    try {
      AdminActionRecordsExportResponse result = apiInstance.adminActionRecordsExport(orgId, taskId, traceId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminActionRecordsApi#adminActionRecordsExport");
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
| **taskId** | **String**|  | [optional] |
| **traceId** | **String**|  | [optional] |

### Return type

[**AdminActionRecordsExportResponse**](AdminActionRecordsExportResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The export file. |  -  |
| **400** | Neither taskId nor traceId was given, a value is not valid, or the selection holds more than 2,000 records. |  -  |
| **404** | No record matches. |  -  |

<a id="adminActionRecordsGet"></a>
# **adminActionRecordsGet**
> AdminActionRecordsGetResponse adminActionRecordsGet(orgId, recordId)

Get one action with the records that continue it

The decision record, and under &#x60;related&#x60; the records that refer to it with &#x60;ref&#x60;. For the request of an approval or of a just-in-time permission these are the answer, the token and each use of the grant. For a decision or a use they are the tool calls that the agent or an MCP server reported afterwards.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminActionRecordsApi;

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

    AdminActionRecordsApi apiInstance = new AdminActionRecordsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String recordId = "recordId_example"; // String | 
    try {
      AdminActionRecordsGetResponse result = apiInstance.adminActionRecordsGet(orgId, recordId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminActionRecordsApi#adminActionRecordsGet");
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
| **recordId** | **String**|  | |

### Return type

[**AdminActionRecordsGetResponse**](AdminActionRecordsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The action |  -  |
| **404** | Unknown record, or a record past the audit retention period. |  -  |

<a id="adminActionRecordsList"></a>
# **adminActionRecordsList**
> AdminActionRecordsListResponse adminActionRecordsList(orgId, agentId, event, result, kind, traceId, taskId, grantId, from, to, limit, before)

List action records

Newest first. Page with &#x60;before&#x60;: pass the &#x60;seq&#x60; of the last record of a page to get the next older page.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminActionRecordsApi;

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

    AdminActionRecordsApi apiInstance = new AdminActionRecordsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    String event = "token.issued"; // String | 
    String result = "issued"; // String | 
    String kind = "decision"; // String | decision: LumoAuth decided. report: an agent told LumoAuth afterwards.
    String traceId = "traceId_example"; // String | The 32 hexadecimal characters of the W3C trace id.
    String taskId = "taskId_example"; // String | 
    String grantId = "approval:57"; // String | The `grantId` of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls).
    OffsetDateTime from = OffsetDateTime.now(); // OffsetDateTime | 
    OffsetDateTime to = OffsetDateTime.now(); // OffsetDateTime | 
    Integer limit = 50; // Integer | 
    Integer before = 56; // Integer | Only records with a lower seq.
    try {
      AdminActionRecordsListResponse result = apiInstance.adminActionRecordsList(orgId, agentId, event, result, kind, traceId, taskId, grantId, from, to, limit, before);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminActionRecordsApi#adminActionRecordsList");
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
| **agentId** | **String**|  | [optional] |
| **event** | **String**|  | [optional] [enum: token.issued, token.refused, ask, mcp.tool, jit.request, jit.decision, jit.token, approval.request, approval.decision, limit, grant.redeem, tool_call] |
| **result** | **String**|  | [optional] [enum: issued, allowed, denied, pending, approved, refused, expired, succeeded, failed, not_run, reported] |
| **kind** | **String**| decision: LumoAuth decided. report: an agent told LumoAuth afterwards. | [optional] [enum: decision, report] |
| **traceId** | **String**| The 32 hexadecimal characters of the W3C trace id. | [optional] |
| **taskId** | **String**|  | [optional] |
| **grantId** | **String**| The &#x60;grantId&#x60; of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). | [optional] |
| **from** | **OffsetDateTime**|  | [optional] |
| **to** | **OffsetDateTime**|  | [optional] |
| **limit** | **Integer**|  | [optional] [default to 50] |
| **before** | **Integer**| Only records with a lower seq. | [optional] |

### Return type

[**AdminActionRecordsListResponse**](AdminActionRecordsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Action records |  -  |
| **400** | A filter value is not valid (the message names it). |  -  |

