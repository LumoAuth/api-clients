# LumoAuth.ApiClient.Api.AdminLumoTetherApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|--------|--------------|-------------|
| [**AdminTetherDevicesApprove**](AdminLumoTetherApi.md#admintetherdevicesapprove) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/approve | Approve a Lumo Tether device |
| [**AdminTetherDevicesGet**](AdminLumoTetherApi.md#admintetherdevicesget) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId} | Get a Lumo Tether device |
| [**AdminTetherDevicesInventory**](AdminLumoTetherApi.md#admintetherdevicesinventory) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory | List the inventory files of a Lumo Tether device |
| [**AdminTetherDevicesInventoryChanges**](AdminLumoTetherApi.md#admintetherdevicesinventorychanges) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory/changes | List the inventory changes of a Lumo Tether device |
| [**AdminTetherDevicesList**](AdminLumoTetherApi.md#admintetherdeviceslist) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices | List Lumo Tether devices |
| [**AdminTetherDevicesRevoke**](AdminLumoTetherApi.md#admintetherdevicesrevoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/revoke | Revoke a Lumo Tether device |
| [**AdminTetherEventsList**](AdminLumoTetherApi.md#admintethereventslist) | **GET** /orgs/{orgId}/api/v1/admin/tether/events | List coding agent events |
| [**AdminTetherEventsListContent**](AdminLumoTetherApi.md#admintethereventslistcontent) | **GET** /orgs/{orgId}/api/v1/admin/tether/events-with-content | List coding agent events with their content |
| [**AdminTetherPolicyGet**](AdminLumoTetherApi.md#admintetherpolicyget) | **GET** /orgs/{orgId}/api/v1/admin/tether/policy | Get the Lumo Tether collection policy |
| [**AdminTetherPolicyUpdate**](AdminLumoTetherApi.md#admintetherpolicyupdate) | **PUT** /orgs/{orgId}/api/v1/admin/tether/policy | Update the Lumo Tether collection policy |
| [**AdminTetherRulesGet**](AdminLumoTetherApi.md#admintetherrulesget) | **GET** /orgs/{orgId}/api/v1/admin/tether/rules | Get the Lumo Tether rules |
| [**AdminTetherRulesReplace**](AdminLumoTetherApi.md#admintetherrulesreplace) | **PUT** /orgs/{orgId}/api/v1/admin/tether/rules | Replace the Lumo Tether rules |
| [**AdminTetherSessionsEvents**](AdminLumoTetherApi.md#admintethersessionsevents) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events | List the events of a session |
| [**AdminTetherSessionsEventsContent**](AdminLumoTetherApi.md#admintethersessionseventscontent) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events-with-content | List the events of a session with their content |
| [**AdminTetherSessionsGet**](AdminLumoTetherApi.md#admintethersessionsget) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id} | Get a coding agent session |
| [**AdminTetherSessionsList**](AdminLumoTetherApi.md#admintethersessionslist) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions | List coding agent sessions |
| [**AdminTetherSettingsGet**](AdminLumoTetherApi.md#admintethersettingsget) | **GET** /orgs/{orgId}/api/v1/admin/tether/settings | Get the Lumo Tether settings |
| [**AdminTetherSettingsUpdate**](AdminLumoTetherApi.md#admintethersettingsupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/tether/settings | Update the Lumo Tether settings |
| [**AdminTetherTokensCreate**](AdminLumoTetherApi.md#admintethertokenscreate) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | Create a Lumo Tether enrollment token |
| [**AdminTetherTokensDelete**](AdminLumoTetherApi.md#admintethertokensdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id} | Delete a Lumo Tether enrollment token |
| [**AdminTetherTokensList**](AdminLumoTetherApi.md#admintethertokenslist) | **GET** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | List Lumo Tether enrollment tokens |
| [**AdminTetherTokensRevoke**](AdminLumoTetherApi.md#admintethertokensrevoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id}/revoke | Revoke a Lumo Tether enrollment token |

<a id="admintetherdevicesapprove"></a>
# **AdminTetherDevicesApprove**
> AdminPoppyUpdateResponse AdminTetherDevicesApprove (string orgId, string deviceId)

Approve a Lumo Tether device

Accepts a device that waits for approval. It sends its records at its next sync.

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
    public class AdminTetherDevicesApproveExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var deviceId = "deviceId_example";  // string | 

            try
            {
                // Approve a Lumo Tether device
                AdminPoppyUpdateResponse result = apiInstance.AdminTetherDevicesApprove(orgId, deviceId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherDevicesApprove: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherDevicesApproveWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Approve a Lumo Tether device
    ApiResponse<AdminPoppyUpdateResponse> response = apiInstance.AdminTetherDevicesApproveWithHttpInfo(orgId, deviceId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherDevicesApproveWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **deviceId** | **string** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The device |  -  |
| **404** | No such device |  -  |
| **409** | conflict: the device does not wait for approval, or the organization&#39;s device allowance is used up (the message says how many devices it may have and how to get more) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintetherdevicesget"></a>
# **AdminTetherDevicesGet**
> AdminPoppyUpdateResponse AdminTetherDevicesGet (string orgId, string deviceId)

Get a Lumo Tether device

One computer: its state, the people on it, and the coding tools that are used there.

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
    public class AdminTetherDevicesGetExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var deviceId = "deviceId_example";  // string | 

            try
            {
                // Get a Lumo Tether device
                AdminPoppyUpdateResponse result = apiInstance.AdminTetherDevicesGet(orgId, deviceId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherDevicesGet: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherDevicesGetWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Get a Lumo Tether device
    ApiResponse<AdminPoppyUpdateResponse> response = apiInstance.AdminTetherDevicesGetWithHttpInfo(orgId, deviceId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherDevicesGetWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **deviceId** | **string** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The device |  -  |
| **404** | No such device |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintetherdevicesinventory"></a>
# **AdminTetherDevicesInventory**
> AdminTetherDevicesListResponse AdminTetherDevicesInventory (string orgId, string deviceId, int? page = null, int? limit = null)

List the inventory files of a Lumo Tether device

The instruction, rules, settings, hook, permission and MCP files that the device reported, system-level files first, then by OS account and path. The inventory holds paths, hashes and facts. It never holds the content of a file or the value of a secret: `secret_vars` are the names of the variables, headers or options that hold one. A path is `sha256:<hex>` when the collection policy hashes paths. Files that the device has not reported within the organization's retention period are not returned.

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
    public class AdminTetherDevicesInventoryExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var deviceId = "deviceId_example";  // string | 
            var page = 1;  // int? |  (optional)  (default to 1)
            var limit = 25;  // int? |  (optional)  (default to 25)

            try
            {
                // List the inventory files of a Lumo Tether device
                AdminTetherDevicesListResponse result = apiInstance.AdminTetherDevicesInventory(orgId, deviceId, page, limit);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherDevicesInventory: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherDevicesInventoryWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List the inventory files of a Lumo Tether device
    ApiResponse<AdminTetherDevicesListResponse> response = apiInstance.AdminTetherDevicesInventoryWithHttpInfo(orgId, deviceId, page, limit);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherDevicesInventoryWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **deviceId** | **string** |  |  |
| **page** | **int?** |  | [optional] [default to 1] |
| **limit** | **int?** |  | [optional] [default to 25] |

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | A page of files |  -  |
| **404** | No such device |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintetherdevicesinventorychanges"></a>
# **AdminTetherDevicesInventoryChanges**
> AdminTetherDevicesListResponse AdminTetherDevicesInventoryChanges (string orgId, string deviceId, int? page = null, int? limit = null)

List the inventory changes of a Lumo Tether device

What differed between two reports of the device, newest first: a new file, a changed file, a removed file, each with its findings (a new hook, a switch to acting without asking, a changed API address, a new or changed MCP server). The first report of a device and OS account is the starting point and lists no change. `alerting` says that a finding of the change raises an alert. Changes older than the organization's retention period are not returned.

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
    public class AdminTetherDevicesInventoryChangesExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var deviceId = "deviceId_example";  // string | 
            var page = 1;  // int? |  (optional)  (default to 1)
            var limit = 25;  // int? |  (optional)  (default to 25)

            try
            {
                // List the inventory changes of a Lumo Tether device
                AdminTetherDevicesListResponse result = apiInstance.AdminTetherDevicesInventoryChanges(orgId, deviceId, page, limit);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherDevicesInventoryChanges: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherDevicesInventoryChangesWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List the inventory changes of a Lumo Tether device
    ApiResponse<AdminTetherDevicesListResponse> response = apiInstance.AdminTetherDevicesInventoryChangesWithHttpInfo(orgId, deviceId, page, limit);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherDevicesInventoryChangesWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **deviceId** | **string** |  |  |
| **page** | **int?** |  | [optional] [default to 1] |
| **limit** | **int?** |  | [optional] [default to 25] |

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | A page of changes |  -  |
| **404** | No such device |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintetherdeviceslist"></a>
# **AdminTetherDevicesList**
> AdminTetherDevicesListResponse AdminTetherDevicesList (string orgId, string? status = null, string? search = null, int? page = null, int? limit = null)

List Lumo Tether devices

The computers that are enrolled in Lumo Tether, newest enrollment first.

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
    public class AdminTetherDevicesListExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var status = "all";  // string? |  (optional)  (default to all)
            var search = "search_example";  // string? | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. (optional) 
            var page = 1;  // int? |  (optional)  (default to 1)
            var limit = 25;  // int? |  (optional)  (default to 25)

            try
            {
                // List Lumo Tether devices
                AdminTetherDevicesListResponse result = apiInstance.AdminTetherDevicesList(orgId, status, search, page, limit);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherDevicesList: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherDevicesListWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List Lumo Tether devices
    ApiResponse<AdminTetherDevicesListResponse> response = apiInstance.AdminTetherDevicesListWithHttpInfo(orgId, status, search, page, limit);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherDevicesListWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **status** | **string?** |  | [optional] [default to all] |
| **search** | **string?** | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. | [optional]  |
| **page** | **int?** |  | [optional] [default to 1] |
| **limit** | **int?** |  | [optional] [default to 25] |

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | A page of devices |  -  |
| **422** | validation_error: unknown status |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintetherdevicesrevoke"></a>
# **AdminTetherDevicesRevoke**
> AdminPoppyUpdateResponse AdminTetherDevicesRevoke (string orgId, string deviceId)

Revoke a Lumo Tether device

Refuses every later request of the device. Another device can then enroll in its place. Its records stay. A device that is already revoked stays as it is.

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
    public class AdminTetherDevicesRevokeExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var deviceId = "deviceId_example";  // string | 

            try
            {
                // Revoke a Lumo Tether device
                AdminPoppyUpdateResponse result = apiInstance.AdminTetherDevicesRevoke(orgId, deviceId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherDevicesRevoke: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherDevicesRevokeWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Revoke a Lumo Tether device
    ApiResponse<AdminPoppyUpdateResponse> response = apiInstance.AdminTetherDevicesRevokeWithHttpInfo(orgId, deviceId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherDevicesRevokeWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **deviceId** | **string** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The device |  -  |
| **404** | No such device |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintethereventslist"></a>
# **AdminTetherEventsList**
> AdminTetherSessionsEventsResponse AdminTetherEventsList (string orgId, string? person = null, string? computer = null, string? repo = null, string? tool = null, string? kind = null, string? category = null, string? risk = null, string? outcome = null, DateOnly? from = null, DateOnly? to = null, string? cursor = null, int? limit = null)

List coding agent events

Prompts, commands, file changes and tool calls of every device, newest first, without content. Without `from`, the last 30 days. Times are UTC. Records older than the organization's retention period are never returned.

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
    public class AdminTetherEventsListExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var person = "person_example";  // string? |  (optional) 
            var computer = "computer_example";  // string? |  (optional) 
            var repo = "repo_example";  // string? |  (optional) 
            var tool = "claude-code";  // string? |  (optional) 
            var kind = "session.start";  // string? |  (optional) 
            var category = "sessions";  // string? |  (optional) 
            var risk = "read";  // string? |  (optional) 
            var outcome = "succeeded";  // string? | `blocked`: a rule stopped the action. `would_block` and `would_ask`: a rule matched and only recorded the action. `asked`: a rule put the action to a person or to the developer (the event carries `approval`). (optional) 
            var from = DateOnly.Parse("2013-10-20");  // DateOnly? |  (optional) 
            var to = DateOnly.Parse("2013-10-20");  // DateOnly? |  (optional) 
            var cursor = "cursor_example";  // string? | `next_cursor` of the previous answer. (optional) 
            var limit = 25;  // int? |  (optional)  (default to 25)

            try
            {
                // List coding agent events
                AdminTetherSessionsEventsResponse result = apiInstance.AdminTetherEventsList(orgId, person, computer, repo, tool, kind, category, risk, outcome, from, to, cursor, limit);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherEventsList: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherEventsListWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List coding agent events
    ApiResponse<AdminTetherSessionsEventsResponse> response = apiInstance.AdminTetherEventsListWithHttpInfo(orgId, person, computer, repo, tool, kind, category, risk, outcome, from, to, cursor, limit);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherEventsListWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **person** | **string?** |  | [optional]  |
| **computer** | **string?** |  | [optional]  |
| **repo** | **string?** |  | [optional]  |
| **tool** | **string?** |  | [optional]  |
| **kind** | **string?** |  | [optional]  |
| **category** | **string?** |  | [optional]  |
| **risk** | **string?** |  | [optional]  |
| **outcome** | **string?** | &#x60;blocked&#x60;: a rule stopped the action. &#x60;would_block&#x60; and &#x60;would_ask&#x60;: a rule matched and only recorded the action. &#x60;asked&#x60;: a rule put the action to a person or to the developer (the event carries &#x60;approval&#x60;). | [optional]  |
| **from** | **DateOnly?** |  | [optional]  |
| **to** | **DateOnly?** |  | [optional]  |
| **cursor** | **string?** | &#x60;next_cursor&#x60; of the previous answer. | [optional]  |
| **limit** | **int?** |  | [optional] [default to 25] |

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Events |  -  |
| **422** | validation_error: an unknown filter value, an unreadable date or cursor |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintethereventslistcontent"></a>
# **AdminTetherEventsListContent**
> AdminTetherSessionsEventsResponse AdminTetherEventsListContent (string orgId, string? person = null, string? computer = null, string? repo = null, string? tool = null, string? kind = null, string? category = null, string? risk = null, string? outcome = null, DateOnly? from = null, DateOnly? to = null, string? cursor = null, int? limit = null)

List coding agent events with their content

Like the list of events, with the recorded prompts, commands, inputs and outputs, and with the same filters. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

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
    public class AdminTetherEventsListContentExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var person = "person_example";  // string? |  (optional) 
            var computer = "computer_example";  // string? |  (optional) 
            var repo = "repo_example";  // string? |  (optional) 
            var tool = "claude-code";  // string? |  (optional) 
            var kind = "session.start";  // string? |  (optional) 
            var category = "sessions";  // string? |  (optional) 
            var risk = "read";  // string? |  (optional) 
            var outcome = "succeeded";  // string? | As on the list of events. (optional) 
            var from = DateOnly.Parse("2013-10-20");  // DateOnly? |  (optional) 
            var to = DateOnly.Parse("2013-10-20");  // DateOnly? |  (optional) 
            var cursor = "cursor_example";  // string? |  (optional) 
            var limit = 25;  // int? |  (optional)  (default to 25)

            try
            {
                // List coding agent events with their content
                AdminTetherSessionsEventsResponse result = apiInstance.AdminTetherEventsListContent(orgId, person, computer, repo, tool, kind, category, risk, outcome, from, to, cursor, limit);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherEventsListContent: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherEventsListContentWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List coding agent events with their content
    ApiResponse<AdminTetherSessionsEventsResponse> response = apiInstance.AdminTetherEventsListContentWithHttpInfo(orgId, person, computer, repo, tool, kind, category, risk, outcome, from, to, cursor, limit);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherEventsListContentWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **person** | **string?** |  | [optional]  |
| **computer** | **string?** |  | [optional]  |
| **repo** | **string?** |  | [optional]  |
| **tool** | **string?** |  | [optional]  |
| **kind** | **string?** |  | [optional]  |
| **category** | **string?** |  | [optional]  |
| **risk** | **string?** |  | [optional]  |
| **outcome** | **string?** | As on the list of events. | [optional]  |
| **from** | **DateOnly?** |  | [optional]  |
| **to** | **DateOnly?** |  | [optional]  |
| **cursor** | **string?** |  | [optional]  |
| **limit** | **int?** |  | [optional] [default to 25] |

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Events |  -  |
| **422** | validation_error |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintetherpolicyget"></a>
# **AdminTetherPolicyGet**
> AdminPoppyUpdateResponse AdminTetherPolicyGet (string orgId)

Get the Lumo Tether collection policy

What Lumo Tether records on developers' computers. The rules have their own endpoint; both share one version number.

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
    public class AdminTetherPolicyGetExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 

            try
            {
                // Get the Lumo Tether collection policy
                AdminPoppyUpdateResponse result = apiInstance.AdminTetherPolicyGet(orgId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherPolicyGet: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherPolicyGetWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Get the Lumo Tether collection policy
    ApiResponse<AdminPoppyUpdateResponse> response = apiInstance.AdminTetherPolicyGetWithHttpInfo(orgId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherPolicyGetWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The policy |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintetherpolicyupdate"></a>
# **AdminTetherPolicyUpdate**
> AdminPoppyUpdateResponse AdminTetherPolicyUpdate (string orgId, AdminTetherPolicyUpdateRequest adminTetherPolicyUpdateRequest)

Update the Lumo Tether collection policy

Send the settings that change; a setting that is not sent keeps its value. Devices apply the new version at their next sync. Tell your developers before you record what they type: in some countries the law or a works council requires it.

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
    public class AdminTetherPolicyUpdateExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var adminTetherPolicyUpdateRequest = new AdminTetherPolicyUpdateRequest(); // AdminTetherPolicyUpdateRequest | 

            try
            {
                // Update the Lumo Tether collection policy
                AdminPoppyUpdateResponse result = apiInstance.AdminTetherPolicyUpdate(orgId, adminTetherPolicyUpdateRequest);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherPolicyUpdate: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherPolicyUpdateWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Update the Lumo Tether collection policy
    ApiResponse<AdminPoppyUpdateResponse> response = apiInstance.AdminTetherPolicyUpdateWithHttpInfo(orgId, adminTetherPolicyUpdateRequest);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherPolicyUpdateWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **adminTetherPolicyUpdateRequest** | [**AdminTetherPolicyUpdateRequest**](AdminTetherPolicyUpdateRequest.md) |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The stored policy |  -  |
| **409** | conflict: the stored version is another one; &#x60;details.version&#x60; names it |  -  |
| **422** | validation_error: the message names the setting |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintetherrulesget"></a>
# **AdminTetherRulesGet**
> AdminPoppyUpdateResponse AdminTetherRulesGet (string orgId)

Get the Lumo Tether rules

The rules that devices apply before a coding agent runs a tool, in order: the first enabled rule that matches decides.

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
    public class AdminTetherRulesGetExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 

            try
            {
                // Get the Lumo Tether rules
                AdminPoppyUpdateResponse result = apiInstance.AdminTetherRulesGet(orgId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherRulesGet: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherRulesGetWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Get the Lumo Tether rules
    ApiResponse<AdminPoppyUpdateResponse> response = apiInstance.AdminTetherRulesGetWithHttpInfo(orgId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherRulesGetWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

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

<a id="admintetherrulesreplace"></a>
# **AdminTetherRulesReplace**
> AdminPoppyUpdateResponse AdminTetherRulesReplace (string orgId, AdminTetherRulesReplaceRequest adminTetherRulesReplaceRequest)

Replace the Lumo Tether rules

Replaces the whole list of rules. A rule that is not in `list` is deleted. Keep the `id` of a rule to keep its history; a rule without one gets a new ID. A rule that keeps its `id` and its `effect` also keeps `severity`, `mode`, `monitor_until` and `approver` when they are not sent. The settings of the rule set (`fail`, `message`, `mode`, `monitor_until`, `ask_seconds`) keep their stored value when they are not sent. Devices apply the new version at their next sync. Whether a Deny rule blocks an action also depends on the plan and the device seats: see `mode` in the settings.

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
    public class AdminTetherRulesReplaceExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var adminTetherRulesReplaceRequest = new AdminTetherRulesReplaceRequest(); // AdminTetherRulesReplaceRequest | 

            try
            {
                // Replace the Lumo Tether rules
                AdminPoppyUpdateResponse result = apiInstance.AdminTetherRulesReplace(orgId, adminTetherRulesReplaceRequest);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherRulesReplace: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherRulesReplaceWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Replace the Lumo Tether rules
    ApiResponse<AdminPoppyUpdateResponse> response = apiInstance.AdminTetherRulesReplaceWithHttpInfo(orgId, adminTetherRulesReplaceRequest);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherRulesReplaceWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **adminTetherRulesReplaceRequest** | [**AdminTetherRulesReplaceRequest**](AdminTetherRulesReplaceRequest.md) |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The stored rules |  -  |
| **409** | conflict: the stored version is another one; &#x60;details.version&#x60; names it |  -  |
| **422** | validation_error: the message names the rule and the setting |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintethersessionsevents"></a>
# **AdminTetherSessionsEvents**
> AdminTetherSessionsEventsResponse AdminTetherSessionsEvents (string orgId, string id, string? cursor = null)

List the events of a session

What happened in a session, oldest first, 100 events at a time, without content. `has_content` says that content was recorded.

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
    public class AdminTetherSessionsEventsExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var id = "id_example";  // string | 
            var cursor = "cursor_example";  // string? | `next_cursor` of the previous answer. (optional) 

            try
            {
                // List the events of a session
                AdminTetherSessionsEventsResponse result = apiInstance.AdminTetherSessionsEvents(orgId, id, cursor);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherSessionsEvents: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherSessionsEventsWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List the events of a session
    ApiResponse<AdminTetherSessionsEventsResponse> response = apiInstance.AdminTetherSessionsEventsWithHttpInfo(orgId, id, cursor);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherSessionsEventsWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **id** | **string** |  |  |
| **cursor** | **string?** | &#x60;next_cursor&#x60; of the previous answer. | [optional]  |

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Events |  -  |
| **404** | No such session |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintethersessionseventscontent"></a>
# **AdminTetherSessionsEventsContent**
> AdminTetherSessionsEventsResponse AdminTetherSessionsEventsContent (string orgId, string id, string? cursor = null)

List the events of a session with their content

Like the events of a session, with the recorded prompts, commands, inputs and outputs. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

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
    public class AdminTetherSessionsEventsContentExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var id = "id_example";  // string | 
            var cursor = "cursor_example";  // string? | `next_cursor` of the previous answer. (optional) 

            try
            {
                // List the events of a session with their content
                AdminTetherSessionsEventsResponse result = apiInstance.AdminTetherSessionsEventsContent(orgId, id, cursor);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherSessionsEventsContent: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherSessionsEventsContentWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List the events of a session with their content
    ApiResponse<AdminTetherSessionsEventsResponse> response = apiInstance.AdminTetherSessionsEventsContentWithHttpInfo(orgId, id, cursor);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherSessionsEventsContentWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **id** | **string** |  |  |
| **cursor** | **string?** | &#x60;next_cursor&#x60; of the previous answer. | [optional]  |

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Events |  -  |
| **404** | No such session |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintethersessionsget"></a>
# **AdminTetherSessionsGet**
> AdminPoppyUpdateResponse AdminTetherSessionsGet (string orgId, string id)

Get a coding agent session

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
    public class AdminTetherSessionsGetExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var id = "id_example";  // string | 

            try
            {
                // Get a coding agent session
                AdminPoppyUpdateResponse result = apiInstance.AdminTetherSessionsGet(orgId, id);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherSessionsGet: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherSessionsGetWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Get a coding agent session
    ApiResponse<AdminPoppyUpdateResponse> response = apiInstance.AdminTetherSessionsGetWithHttpInfo(orgId, id);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherSessionsGetWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **id** | **string** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The session |  -  |
| **404** | No such session, or it is older than the retention period |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintethersessionslist"></a>
# **AdminTetherSessionsList**
> AdminTetherDevicesListResponse AdminTetherSessionsList (string orgId, string? person = null, string? computer = null, string? repo = null, string? tool = null, DateOnly? from = null, DateOnly? to = null, int? page = null, int? limit = null)

List coding agent sessions

The sessions of coding agents, latest activity first. Times are UTC. Records older than the organization's retention period are never returned.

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
    public class AdminTetherSessionsListExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var person = "person_example";  // string? | Part of a name, an email address or an OS account. (optional) 
            var computer = "computer_example";  // string? | Part of a host name, or a device ID. (optional) 
            var repo = github.com/acme/app;  // string? |  (optional) 
            var tool = "claude-code";  // string? |  (optional) 
            var from = DateOnly.Parse("2013-10-20");  // DateOnly? | First day. (optional) 
            var to = DateOnly.Parse("2013-10-20");  // DateOnly? | Last day, included. (optional) 
            var page = 1;  // int? |  (optional)  (default to 1)
            var limit = 25;  // int? |  (optional)  (default to 25)

            try
            {
                // List coding agent sessions
                AdminTetherDevicesListResponse result = apiInstance.AdminTetherSessionsList(orgId, person, computer, repo, tool, from, to, page, limit);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherSessionsList: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherSessionsListWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List coding agent sessions
    ApiResponse<AdminTetherDevicesListResponse> response = apiInstance.AdminTetherSessionsListWithHttpInfo(orgId, person, computer, repo, tool, from, to, page, limit);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherSessionsListWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **person** | **string?** | Part of a name, an email address or an OS account. | [optional]  |
| **computer** | **string?** | Part of a host name, or a device ID. | [optional]  |
| **repo** | **string?** |  | [optional]  |
| **tool** | **string?** |  | [optional]  |
| **from** | **DateOnly?** | First day. | [optional]  |
| **to** | **DateOnly?** | Last day, included. | [optional]  |
| **page** | **int?** |  | [optional] [default to 1] |
| **limit** | **int?** |  | [optional] [default to 25] |

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | A page of sessions |  -  |
| **422** | validation_error: an unknown filter value or an unreadable date |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintethersettingsget"></a>
# **AdminTetherSettingsGet**
> AdminTetherSettingsGetResponse AdminTetherSettingsGet (string orgId)

Get the Lumo Tether settings

Whether a new device waits for approval, how long records are kept, whether rules deny or only record now, and how many devices may enroll. The mode and the device numbers follow the plan and the device seats; they are read-only here.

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
    public class AdminTetherSettingsGetExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 

            try
            {
                // Get the Lumo Tether settings
                AdminTetherSettingsGetResponse result = apiInstance.AdminTetherSettingsGet(orgId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherSettingsGet: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherSettingsGetWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Get the Lumo Tether settings
    ApiResponse<AdminTetherSettingsGetResponse> response = apiInstance.AdminTetherSettingsGetWithHttpInfo(orgId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherSettingsGetWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |

### Return type

[**AdminTetherSettingsGetResponse**](AdminTetherSettingsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The settings |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintethersettingsupdate"></a>
# **AdminTetherSettingsUpdate**
> AdminPoppyUpdateResponse AdminTetherSettingsUpdate (string orgId, AdminTetherSettingsUpdateRequest adminTetherSettingsUpdateRequest)

Update the Lumo Tether settings

A setting that is not sent keeps its value. A shorter retention period deletes older records the next night; they cannot be restored. Switching approval off does not approve the devices that already wait.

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
    public class AdminTetherSettingsUpdateExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var adminTetherSettingsUpdateRequest = new AdminTetherSettingsUpdateRequest(); // AdminTetherSettingsUpdateRequest | 

            try
            {
                // Update the Lumo Tether settings
                AdminPoppyUpdateResponse result = apiInstance.AdminTetherSettingsUpdate(orgId, adminTetherSettingsUpdateRequest);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherSettingsUpdate: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherSettingsUpdateWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Update the Lumo Tether settings
    ApiResponse<AdminPoppyUpdateResponse> response = apiInstance.AdminTetherSettingsUpdateWithHttpInfo(orgId, adminTetherSettingsUpdateRequest);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherSettingsUpdateWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **adminTetherSettingsUpdateRequest** | [**AdminTetherSettingsUpdateRequest**](AdminTetherSettingsUpdateRequest.md) |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The stored settings |  -  |
| **422** | validation_error |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintethertokenscreate"></a>
# **AdminTetherTokensCreate**
> AdminPoppyUpdateResponse AdminTetherTokensCreate (string orgId, AdminTetherTokensCreateRequest adminTetherTokensCreateRequest)

Create a Lumo Tether enrollment token

A computer enrolls with the token without anyone signing in. The answer holds the token; it cannot be read again.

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
    public class AdminTetherTokensCreateExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var adminTetherTokensCreateRequest = new AdminTetherTokensCreateRequest(); // AdminTetherTokensCreateRequest | 

            try
            {
                // Create a Lumo Tether enrollment token
                AdminPoppyUpdateResponse result = apiInstance.AdminTetherTokensCreate(orgId, adminTetherTokensCreateRequest);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherTokensCreate: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherTokensCreateWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Create a Lumo Tether enrollment token
    ApiResponse<AdminPoppyUpdateResponse> response = apiInstance.AdminTetherTokensCreateWithHttpInfo(orgId, adminTetherTokensCreateRequest);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherTokensCreateWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **adminTetherTokensCreateRequest** | [**AdminTetherTokensCreateRequest**](AdminTetherTokensCreateRequest.md) |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **201** | The token. &#x60;token&#x60; is returned only here. |  -  |
| **422** | validation_error |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintethertokensdelete"></a>
# **AdminTetherTokensDelete**
> MessageResponse AdminTetherTokensDelete (string orgId, string id)

Delete a Lumo Tether enrollment token

Removes a token that was revoked or has expired from the list. A token that can still enroll computers is refused: revoke it first. Computers that the token enrolled stay enrolled.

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
    public class AdminTetherTokensDeleteExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var id = "id_example";  // string | 

            try
            {
                // Delete a Lumo Tether enrollment token
                MessageResponse result = apiInstance.AdminTetherTokensDelete(orgId, id);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherTokensDelete: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherTokensDeleteWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Delete a Lumo Tether enrollment token
    ApiResponse<MessageResponse> response = apiInstance.AdminTetherTokensDeleteWithHttpInfo(orgId, id);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherTokensDeleteWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **id** | **string** |  |  |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The token is deleted |  -  |
| **404** | No such token |  -  |
| **409** | conflict: the token is neither revoked nor expired |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintethertokenslist"></a>
# **AdminTetherTokensList**
> AdminTetherDevicesListResponse AdminTetherTokensList (string orgId, int? page = null, int? limit = null)

List Lumo Tether enrollment tokens

The enrollment tokens, newest first. The token itself is never returned here, only its first characters.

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
    public class AdminTetherTokensListExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var page = 1;  // int? |  (optional)  (default to 1)
            var limit = 25;  // int? |  (optional)  (default to 25)

            try
            {
                // List Lumo Tether enrollment tokens
                AdminTetherDevicesListResponse result = apiInstance.AdminTetherTokensList(orgId, page, limit);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherTokensList: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherTokensListWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List Lumo Tether enrollment tokens
    ApiResponse<AdminTetherDevicesListResponse> response = apiInstance.AdminTetherTokensListWithHttpInfo(orgId, page, limit);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherTokensListWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **page** | **int?** |  | [optional] [default to 1] |
| **limit** | **int?** |  | [optional] [default to 25] |

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | A page of tokens |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admintethertokensrevoke"></a>
# **AdminTetherTokensRevoke**
> AdminPoppyUpdateResponse AdminTetherTokensRevoke (string orgId, string id)

Revoke a Lumo Tether enrollment token

No more computers can enroll with the token. Computers that it enrolled stay enrolled.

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
    public class AdminTetherTokensRevokeExample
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
            var apiInstance = new AdminLumoTetherApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var id = "id_example";  // string | 

            try
            {
                // Revoke a Lumo Tether enrollment token
                AdminPoppyUpdateResponse result = apiInstance.AdminTetherTokensRevoke(orgId, id);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherTokensRevoke: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminTetherTokensRevokeWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Revoke a Lumo Tether enrollment token
    ApiResponse<AdminPoppyUpdateResponse> response = apiInstance.AdminTetherTokensRevokeWithHttpInfo(orgId, id);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminLumoTetherApi.AdminTetherTokensRevokeWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **id** | **string** |  |  |

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The token, without its value |  -  |
| **404** | No such token |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

