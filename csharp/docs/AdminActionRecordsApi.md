# LumoAuth.ApiClient.Api.AdminActionRecordsApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|--------|--------------|-------------|
| [**AdminActionRecordsExport**](AdminActionRecordsApi.md#adminactionrecordsexport) | **GET** /orgs/{orgId}/api/v1/admin/action-records/export | Export the action records of one task or one trace as a signed file |
| [**AdminActionRecordsGet**](AdminActionRecordsApi.md#adminactionrecordsget) | **GET** /orgs/{orgId}/api/v1/admin/action-records/{recordId} | Get one action with the records that continue it |
| [**AdminActionRecordsList**](AdminActionRecordsApi.md#adminactionrecordslist) | **GET** /orgs/{orgId}/api/v1/admin/action-records | List action records |

<a id="adminactionrecordsexport"></a>
# **AdminActionRecordsExport**
> AdminActionRecordsExportResponse AdminActionRecordsExport (string orgId, string? taskId = null, string? traceId = null)

Export the action records of one task or one trace as a signed file

Returns a JSON file with the records in chain order, each with its own signature, a signed manifest that binds the set, and the public keys. The file verifies offline. Give taskId, traceId or both. At most 2,000 records; a larger selection is refused. The export is written to the audit log.

### Example
```csharp
using System.Collections.Generic;
using System.Diagnostics;
using System.Net.Http;
using LumoAuth.ApiClient.Api;
using LumoAuth.ApiClient.Client;
using LumoAuth.ApiClient.Model;

namespace Example
{
    public class AdminActionRecordsExportExample
    {
        public static void Main()
        {
            Configuration config = new Configuration();
            config.BasePath = "https://app.lumoauth.dev";
            // Configure API key authorization: ApiKeyAuth
            config.AddApiKey("X-API-Key", "YOUR_API_KEY");
            // Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
            // config.AddApiKeyPrefix("X-API-Key", "Bearer");
            // Configure Bearer token for authorization: BearerAuth
            config.AccessToken = "YOUR_BEARER_TOKEN";

            // create instances of HttpClient, HttpClientHandler to be reused later with different Api classes
            HttpClientHandler httpClientHandler = new HttpClientHandler { AllowAutoRedirect = false };
            HttpClient httpClient = new HttpClient(httpClientHandler);
            var apiInstance = new AdminActionRecordsApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var taskId = "taskId_example";  // string? |  (optional) 
            var traceId = "traceId_example";  // string? |  (optional) 

            try
            {
                // Export the action records of one task or one trace as a signed file
                AdminActionRecordsExportResponse result = apiInstance.AdminActionRecordsExport(orgId, taskId, traceId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminActionRecordsApi.AdminActionRecordsExport: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminActionRecordsExportWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Export the action records of one task or one trace as a signed file
    ApiResponse<AdminActionRecordsExportResponse> response = apiInstance.AdminActionRecordsExportWithHttpInfo(orgId, taskId, traceId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminActionRecordsApi.AdminActionRecordsExportWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **taskId** | **string?** |  | [optional]  |
| **traceId** | **string?** |  | [optional]  |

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

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="adminactionrecordsget"></a>
# **AdminActionRecordsGet**
> AdminActionRecordsGetResponse AdminActionRecordsGet (string orgId, string recordId)

Get one action with the records that continue it

The decision record, and under `related` the records that refer to it with `ref`. For the request of an approval or of a just-in-time permission these are the answer, the token and each use of the grant. For a decision or a use they are the tool calls that the agent or an MCP server reported afterwards.

### Example
```csharp
using System.Collections.Generic;
using System.Diagnostics;
using System.Net.Http;
using LumoAuth.ApiClient.Api;
using LumoAuth.ApiClient.Client;
using LumoAuth.ApiClient.Model;

namespace Example
{
    public class AdminActionRecordsGetExample
    {
        public static void Main()
        {
            Configuration config = new Configuration();
            config.BasePath = "https://app.lumoauth.dev";
            // Configure API key authorization: ApiKeyAuth
            config.AddApiKey("X-API-Key", "YOUR_API_KEY");
            // Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
            // config.AddApiKeyPrefix("X-API-Key", "Bearer");
            // Configure Bearer token for authorization: BearerAuth
            config.AccessToken = "YOUR_BEARER_TOKEN";

            // create instances of HttpClient, HttpClientHandler to be reused later with different Api classes
            HttpClientHandler httpClientHandler = new HttpClientHandler { AllowAutoRedirect = false };
            HttpClient httpClient = new HttpClient(httpClientHandler);
            var apiInstance = new AdminActionRecordsApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var recordId = "recordId_example";  // string | 

            try
            {
                // Get one action with the records that continue it
                AdminActionRecordsGetResponse result = apiInstance.AdminActionRecordsGet(orgId, recordId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminActionRecordsApi.AdminActionRecordsGet: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminActionRecordsGetWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Get one action with the records that continue it
    ApiResponse<AdminActionRecordsGetResponse> response = apiInstance.AdminActionRecordsGetWithHttpInfo(orgId, recordId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminActionRecordsApi.AdminActionRecordsGetWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **recordId** | **string** |  |  |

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

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="adminactionrecordslist"></a>
# **AdminActionRecordsList**
> AdminActionRecordsListResponse AdminActionRecordsList (string orgId, string? agentId = null, string? varEvent = null, string? result = null, string? kind = null, string? traceId = null, string? taskId = null, string? grantId = null, DateTime? from = null, DateTime? to = null, int? limit = null, int? before = null)

List action records

Newest first. Page with `before`: pass the `seq` of the last record of a page to get the next older page.

### Example
```csharp
using System.Collections.Generic;
using System.Diagnostics;
using System.Net.Http;
using LumoAuth.ApiClient.Api;
using LumoAuth.ApiClient.Client;
using LumoAuth.ApiClient.Model;

namespace Example
{
    public class AdminActionRecordsListExample
    {
        public static void Main()
        {
            Configuration config = new Configuration();
            config.BasePath = "https://app.lumoauth.dev";
            // Configure API key authorization: ApiKeyAuth
            config.AddApiKey("X-API-Key", "YOUR_API_KEY");
            // Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
            // config.AddApiKeyPrefix("X-API-Key", "Bearer");
            // Configure Bearer token for authorization: BearerAuth
            config.AccessToken = "YOUR_BEARER_TOKEN";

            // create instances of HttpClient, HttpClientHandler to be reused later with different Api classes
            HttpClientHandler httpClientHandler = new HttpClientHandler { AllowAutoRedirect = false };
            HttpClient httpClient = new HttpClient(httpClientHandler);
            var apiInstance = new AdminActionRecordsApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var agentId = "agentId_example";  // string? |  (optional) 
            var varEvent = "token.issued";  // string? |  (optional) 
            var result = "issued";  // string? |  (optional) 
            var kind = "decision";  // string? | decision: LumoAuth decided. report: an agent told LumoAuth afterwards. (optional) 
            var traceId = "traceId_example";  // string? | The 32 hexadecimal characters of the W3C trace id. (optional) 
            var taskId = "taskId_example";  // string? |  (optional) 
            var grantId = approval:57;  // string? | The `grantId` of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). (optional) 
            var from = DateTime.Parse("2013-10-20T19:20:30+01:00");  // DateTime? |  (optional) 
            var to = DateTime.Parse("2013-10-20T19:20:30+01:00");  // DateTime? |  (optional) 
            var limit = 50;  // int? |  (optional)  (default to 50)
            var before = 56;  // int? | Only records with a lower seq. (optional) 

            try
            {
                // List action records
                AdminActionRecordsListResponse result = apiInstance.AdminActionRecordsList(orgId, agentId, varEvent, result, kind, traceId, taskId, grantId, from, to, limit, before);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminActionRecordsApi.AdminActionRecordsList: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminActionRecordsListWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List action records
    ApiResponse<AdminActionRecordsListResponse> response = apiInstance.AdminActionRecordsListWithHttpInfo(orgId, agentId, varEvent, result, kind, traceId, taskId, grantId, from, to, limit, before);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminActionRecordsApi.AdminActionRecordsListWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **agentId** | **string?** |  | [optional]  |
| **varEvent** | **string?** |  | [optional]  |
| **result** | **string?** |  | [optional]  |
| **kind** | **string?** | decision: LumoAuth decided. report: an agent told LumoAuth afterwards. | [optional]  |
| **traceId** | **string?** | The 32 hexadecimal characters of the W3C trace id. | [optional]  |
| **taskId** | **string?** |  | [optional]  |
| **grantId** | **string?** | The &#x60;grantId&#x60; of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). | [optional]  |
| **from** | **DateTime?** |  | [optional]  |
| **to** | **DateTime?** |  | [optional]  |
| **limit** | **int?** |  | [optional] [default to 50] |
| **before** | **int?** | Only records with a lower seq. | [optional]  |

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

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

