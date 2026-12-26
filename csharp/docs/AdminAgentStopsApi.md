# LumoAuth.ApiClient.Api.AdminAgentStopsApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|--------|--------------|-------------|
| [**AdminAgentStopsKillSwitchTestLast**](AdminAgentStopsApi.md#adminagentstopskillswitchtestlast) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Get the result of the last kill switch test |
| [**AdminAgentStopsKillSwitchTestRun**](AdminAgentStopsApi.md#adminagentstopskillswitchtestrun) | **POST** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Test the kill switch on a disposable agent |
| [**AdminAgentStopsList**](AdminAgentStopsApi.md#adminagentstopslist) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops | List the stops of agents |
| [**AdminAgentStopsReport**](AdminAgentStopsApi.md#adminagentstopsreport) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/{stopId} | Get the containment report of one stop |
| [**AdminAgentStopsRules**](AdminAgentStopsApi.md#adminagentstopsrules) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/rules | List the automatic stop rules |
| [**AdminAgentStopsRulesUpdate**](AdminAgentStopsApi.md#adminagentstopsrulesupdate) | **PUT** /orgs/{orgId}/api/v1/admin/agent-stops/rules | Change automatic stop rules |

<a id="adminagentstopskillswitchtestlast"></a>
# **AdminAgentStopsKillSwitchTestLast**
> AdminAgentStopsKillSwitchTestLastResponse AdminAgentStopsKillSwitchTestLast (string orgId)

Get the result of the last kill switch test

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
    public class AdminAgentStopsKillSwitchTestLastExample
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
            var apiInstance = new AdminAgentStopsApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 

            try
            {
                // Get the result of the last kill switch test
                AdminAgentStopsKillSwitchTestLastResponse result = apiInstance.AdminAgentStopsKillSwitchTestLast(orgId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminAgentStopsApi.AdminAgentStopsKillSwitchTestLast: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminAgentStopsKillSwitchTestLastWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Get the result of the last kill switch test
    ApiResponse<AdminAgentStopsKillSwitchTestLastResponse> response = apiInstance.AdminAgentStopsKillSwitchTestLastWithHttpInfo(orgId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminAgentStopsApi.AdminAgentStopsKillSwitchTestLastWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |

### Return type

[**AdminAgentStopsKillSwitchTestLastResponse**](AdminAgentStopsKillSwitchTestLastResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The last test, or null when none ran yet |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="adminagentstopskillswitchtestrun"></a>
# **AdminAgentStopsKillSwitchTestRun**
> AdminAgentStopsKillSwitchTestRunResponse AdminAgentStopsKillSwitchTestRun (string orgId)

Test the kill switch on a disposable agent

Creates a test agent, issues it a token, suspends it, checks that the token and the agent are refused, and deletes it. No real agent is touched. At most one test per organization per minute.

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
    public class AdminAgentStopsKillSwitchTestRunExample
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
            var apiInstance = new AdminAgentStopsApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 

            try
            {
                // Test the kill switch on a disposable agent
                AdminAgentStopsKillSwitchTestRunResponse result = apiInstance.AdminAgentStopsKillSwitchTestRun(orgId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminAgentStopsApi.AdminAgentStopsKillSwitchTestRun: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminAgentStopsKillSwitchTestRunWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Test the kill switch on a disposable agent
    ApiResponse<AdminAgentStopsKillSwitchTestRunResponse> response = apiInstance.AdminAgentStopsKillSwitchTestRunWithHttpInfo(orgId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminAgentStopsApi.AdminAgentStopsKillSwitchTestRunWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |

### Return type

[**AdminAgentStopsKillSwitchTestRunResponse**](AdminAgentStopsKillSwitchTestRunResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The test ran. &#x60;passed&#x60; says whether every step held. |  -  |
| **429** | A test ran less than a minute ago. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="adminagentstopslist"></a>
# **AdminAgentStopsList**
> AdminAgentStopsListResponse AdminAgentStopsList (string orgId, string? agentId = null, int? limit = null)

List the stops of agents

Newest first: every use of the kill switch, every automatic stop and every deletion. Kill switch tests are left out unless an agent id of a test agent is given.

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
    public class AdminAgentStopsListExample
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
            var apiInstance = new AdminAgentStopsApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var agentId = "agentId_example";  // string? | Only the stops of this agent. (optional) 
            var limit = 20;  // int? |  (optional)  (default to 20)

            try
            {
                // List the stops of agents
                AdminAgentStopsListResponse result = apiInstance.AdminAgentStopsList(orgId, agentId, limit);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminAgentStopsApi.AdminAgentStopsList: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminAgentStopsListWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List the stops of agents
    ApiResponse<AdminAgentStopsListResponse> response = apiInstance.AdminAgentStopsListWithHttpInfo(orgId, agentId, limit);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminAgentStopsApi.AdminAgentStopsListWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **agentId** | **string?** | Only the stops of this agent. | [optional]  |
| **limit** | **int?** |  | [optional] [default to 20] |

### Return type

[**AdminAgentStopsListResponse**](AdminAgentStopsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Stops |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="adminagentstopsreport"></a>
# **AdminAgentStopsReport**
> AdminAgentStopsReportResponse AdminAgentStopsReport (string orgId, string stopId)

Get the containment report of one stop

What the stop ended, where it holds already, until when a token that was alive can still be accepted by a resource server that verifies it by itself, what LumoAuth admitted for the agent after the stop (this list should be empty) and what was reported after the stop.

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
    public class AdminAgentStopsReportExample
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
            var apiInstance = new AdminAgentStopsApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var stopId = "stopId_example";  // string | 

            try
            {
                // Get the containment report of one stop
                AdminAgentStopsReportResponse result = apiInstance.AdminAgentStopsReport(orgId, stopId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminAgentStopsApi.AdminAgentStopsReport: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminAgentStopsReportWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Get the containment report of one stop
    ApiResponse<AdminAgentStopsReportResponse> response = apiInstance.AdminAgentStopsReportWithHttpInfo(orgId, stopId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminAgentStopsApi.AdminAgentStopsReportWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **stopId** | **string** |  |  |

### Return type

[**AdminAgentStopsReportResponse**](AdminAgentStopsReportResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The containment report |  -  |
| **404** | Unknown stop. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="adminagentstopsrules"></a>
# **AdminAgentStopsRules**
> AdminAgentStopsRulesResponse AdminAgentStopsRules (string orgId)

List the automatic stop rules

Every rule with its threshold, its response (alert or suspend), the fixed window, the default and the range that the threshold may take.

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
    public class AdminAgentStopsRulesExample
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
            var apiInstance = new AdminAgentStopsApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 

            try
            {
                // List the automatic stop rules
                AdminAgentStopsRulesResponse result = apiInstance.AdminAgentStopsRules(orgId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminAgentStopsApi.AdminAgentStopsRules: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminAgentStopsRulesWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List the automatic stop rules
    ApiResponse<AdminAgentStopsRulesResponse> response = apiInstance.AdminAgentStopsRulesWithHttpInfo(orgId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminAgentStopsApi.AdminAgentStopsRulesWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |

### Return type

[**AdminAgentStopsRulesResponse**](AdminAgentStopsRulesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The rules |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="adminagentstopsrulesupdate"></a>
# **AdminAgentStopsRulesUpdate**
> AdminAgentStopsRulesResponse AdminAgentStopsRulesUpdate (string orgId, AdminAgentStopsRulesUpdateRequest adminAgentStopsRulesUpdateRequest)

Change automatic stop rules

Send only the rules to change. A rule that is not named keeps its setting. A threshold outside the rule's range is refused, and so is an unknown rule or field value. The change is written to the audit log.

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
    public class AdminAgentStopsRulesUpdateExample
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
            var apiInstance = new AdminAgentStopsApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var adminAgentStopsRulesUpdateRequest = new AdminAgentStopsRulesUpdateRequest(); // AdminAgentStopsRulesUpdateRequest | 

            try
            {
                // Change automatic stop rules
                AdminAgentStopsRulesResponse result = apiInstance.AdminAgentStopsRulesUpdate(orgId, adminAgentStopsRulesUpdateRequest);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminAgentStopsApi.AdminAgentStopsRulesUpdate: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminAgentStopsRulesUpdateWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Change automatic stop rules
    ApiResponse<AdminAgentStopsRulesResponse> response = apiInstance.AdminAgentStopsRulesUpdateWithHttpInfo(orgId, adminAgentStopsRulesUpdateRequest);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminAgentStopsApi.AdminAgentStopsRulesUpdateWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **adminAgentStopsRulesUpdateRequest** | [**AdminAgentStopsRulesUpdateRequest**](AdminAgentStopsRulesUpdateRequest.md) |  |  |

### Return type

[**AdminAgentStopsRulesResponse**](AdminAgentStopsRulesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The rules after the change |  -  |
| **400** | Unknown rule, a threshold outside the range, or a value of the wrong type. Nothing was changed. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

