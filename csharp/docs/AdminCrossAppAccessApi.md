# LumoAuth.ApiClient.Api.AdminCrossAppAccessApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|--------|--------------|-------------|
| [**AdminCrossAppAccessClientGet**](AdminCrossAppAccessApi.md#admincrossappaccessclientget) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Get the Cross App Access flags of an OAuth client |
| [**AdminCrossAppAccessClientUpdate**](AdminCrossAppAccessApi.md#admincrossappaccessclientupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Set the Cross App Access flags of an OAuth client (only the fields that are sent change) |
| [**AdminCrossAppAccessIssuersCreate**](AdminCrossAppAccessApi.md#admincrossappaccessissuerscreate) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | Register a trusted issuer of Cross App Access |
| [**AdminCrossAppAccessIssuersDelete**](AdminCrossAppAccessApi.md#admincrossappaccessissuersdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Remove a trusted issuer of Cross App Access |
| [**AdminCrossAppAccessIssuersGet**](AdminCrossAppAccessApi.md#admincrossappaccessissuersget) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Get a trusted issuer of Cross App Access |
| [**AdminCrossAppAccessIssuersList**](AdminCrossAppAccessApi.md#admincrossappaccessissuerslist) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | List the trusted issuers of Cross App Access |
| [**AdminCrossAppAccessIssuersUpdate**](AdminCrossAppAccessApi.md#admincrossappaccessissuersupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Update a trusted issuer of Cross App Access (only the fields that are sent change) |
| [**AdminCrossAppAccessPoliciesCreate**](AdminCrossAppAccessApi.md#admincrossappaccesspoliciescreate) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | Create a Cross App Access grant policy |
| [**AdminCrossAppAccessPoliciesDelete**](AdminCrossAppAccessApi.md#admincrossappaccesspoliciesdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Delete a Cross App Access grant policy |
| [**AdminCrossAppAccessPoliciesGet**](AdminCrossAppAccessApi.md#admincrossappaccesspoliciesget) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Get a Cross App Access grant policy |
| [**AdminCrossAppAccessPoliciesList**](AdminCrossAppAccessApi.md#admincrossappaccesspolicieslist) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | List the Cross App Access grant policies |
| [**AdminCrossAppAccessPoliciesUpdate**](AdminCrossAppAccessApi.md#admincrossappaccesspoliciesupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Update a Cross App Access grant policy (only the fields that are sent change) |

<a id="admincrossappaccessclientget"></a>
# **AdminCrossAppAccessClientGet**
> AdminCrossAppAccessClientGetResponse AdminCrossAppAccessClientGet (string orgId, string clientId)

Get the Cross App Access flags of an OAuth client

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
    public class AdminCrossAppAccessClientGetExample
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
            var apiInstance = new AdminCrossAppAccessApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var clientId = "clientId_example";  // string | 

            try
            {
                // Get the Cross App Access flags of an OAuth client
                AdminCrossAppAccessClientGetResponse result = apiInstance.AdminCrossAppAccessClientGet(orgId, clientId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessClientGet: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminCrossAppAccessClientGetWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Get the Cross App Access flags of an OAuth client
    ApiResponse<AdminCrossAppAccessClientGetResponse> response = apiInstance.AdminCrossAppAccessClientGetWithHttpInfo(orgId, clientId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessClientGetWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **clientId** | **string** |  |  |

### Return type

[**AdminCrossAppAccessClientGetResponse**](AdminCrossAppAccessClientGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The flags |  -  |
| **404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admincrossappaccessclientupdate"></a>
# **AdminCrossAppAccessClientUpdate**
> AdminCrossAppAccessClientUpdateResponse AdminCrossAppAccessClientUpdate (string orgId, string clientId, CrossAppAccessClientWrite crossAppAccessClientWrite)

Set the Cross App Access flags of an OAuth client (only the fields that are sent change)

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
    public class AdminCrossAppAccessClientUpdateExample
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
            var apiInstance = new AdminCrossAppAccessApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var clientId = "clientId_example";  // string | 
            var crossAppAccessClientWrite = new CrossAppAccessClientWrite(); // CrossAppAccessClientWrite | 

            try
            {
                // Set the Cross App Access flags of an OAuth client (only the fields that are sent change)
                AdminCrossAppAccessClientUpdateResponse result = apiInstance.AdminCrossAppAccessClientUpdate(orgId, clientId, crossAppAccessClientWrite);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessClientUpdate: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminCrossAppAccessClientUpdateWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Set the Cross App Access flags of an OAuth client (only the fields that are sent change)
    ApiResponse<AdminCrossAppAccessClientUpdateResponse> response = apiInstance.AdminCrossAppAccessClientUpdateWithHttpInfo(orgId, clientId, crossAppAccessClientWrite);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessClientUpdateWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **clientId** | **string** |  |  |
| **crossAppAccessClientWrite** | [**CrossAppAccessClientWrite**](CrossAppAccessClientWrite.md) |  |  |

### Return type

[**AdminCrossAppAccessClientUpdateResponse**](AdminCrossAppAccessClientUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |
| **400** | A field is invalid, or a public client should redeem assertions. |  -  |
| **403** | The client holds a privilege that the caller may not hand out. |  -  |
| **404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admincrossappaccessissuerscreate"></a>
# **AdminCrossAppAccessIssuersCreate**
> AdminCrossAppAccessIssuersCreateResponse AdminCrossAppAccessIssuersCreate (string orgId, CrossAppAccessIssuerWrite crossAppAccessIssuerWrite)

Register a trusted issuer of Cross App Access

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
    public class AdminCrossAppAccessIssuersCreateExample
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
            var apiInstance = new AdminCrossAppAccessApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var crossAppAccessIssuerWrite = new CrossAppAccessIssuerWrite(); // CrossAppAccessIssuerWrite | 

            try
            {
                // Register a trusted issuer of Cross App Access
                AdminCrossAppAccessIssuersCreateResponse result = apiInstance.AdminCrossAppAccessIssuersCreate(orgId, crossAppAccessIssuerWrite);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessIssuersCreate: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminCrossAppAccessIssuersCreateWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Register a trusted issuer of Cross App Access
    ApiResponse<AdminCrossAppAccessIssuersCreateResponse> response = apiInstance.AdminCrossAppAccessIssuersCreateWithHttpInfo(orgId, crossAppAccessIssuerWrite);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessIssuersCreateWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **crossAppAccessIssuerWrite** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md) |  |  |

### Return type

[**AdminCrossAppAccessIssuersCreateResponse**](AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **201** | Registered |  -  |
| **400** | A field is missing, unknown or invalid (details names each one), or the issuer is already registered. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admincrossappaccessissuersdelete"></a>
# **AdminCrossAppAccessIssuersDelete**
> MessageResponse AdminCrossAppAccessIssuersDelete (string orgId, string issuerId)

Remove a trusted issuer of Cross App Access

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
    public class AdminCrossAppAccessIssuersDeleteExample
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
            var apiInstance = new AdminCrossAppAccessApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var issuerId = "issuerId_example";  // string | 

            try
            {
                // Remove a trusted issuer of Cross App Access
                MessageResponse result = apiInstance.AdminCrossAppAccessIssuersDelete(orgId, issuerId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessIssuersDelete: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminCrossAppAccessIssuersDeleteWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Remove a trusted issuer of Cross App Access
    ApiResponse<MessageResponse> response = apiInstance.AdminCrossAppAccessIssuersDeleteWithHttpInfo(orgId, issuerId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessIssuersDeleteWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **issuerId** | **string** |  |  |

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
| **200** | Removed |  -  |
| **404** | Trusted issuer not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admincrossappaccessissuersget"></a>
# **AdminCrossAppAccessIssuersGet**
> AdminCrossAppAccessIssuersGetResponse AdminCrossAppAccessIssuersGet (string orgId, string issuerId)

Get a trusted issuer of Cross App Access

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
    public class AdminCrossAppAccessIssuersGetExample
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
            var apiInstance = new AdminCrossAppAccessApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var issuerId = "issuerId_example";  // string | 

            try
            {
                // Get a trusted issuer of Cross App Access
                AdminCrossAppAccessIssuersGetResponse result = apiInstance.AdminCrossAppAccessIssuersGet(orgId, issuerId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessIssuersGet: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminCrossAppAccessIssuersGetWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Get a trusted issuer of Cross App Access
    ApiResponse<AdminCrossAppAccessIssuersGetResponse> response = apiInstance.AdminCrossAppAccessIssuersGetWithHttpInfo(orgId, issuerId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessIssuersGetWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **issuerId** | **string** |  |  |

### Return type

[**AdminCrossAppAccessIssuersGetResponse**](AdminCrossAppAccessIssuersGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The trusted issuer |  -  |
| **404** | Trusted issuer not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admincrossappaccessissuerslist"></a>
# **AdminCrossAppAccessIssuersList**
> AdminCrossAppAccessIssuersListResponse AdminCrossAppAccessIssuersList (string orgId)

List the trusted issuers of Cross App Access

The external identity providers whose identity assertions the organization accepts, newest first.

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
    public class AdminCrossAppAccessIssuersListExample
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
            var apiInstance = new AdminCrossAppAccessApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 

            try
            {
                // List the trusted issuers of Cross App Access
                AdminCrossAppAccessIssuersListResponse result = apiInstance.AdminCrossAppAccessIssuersList(orgId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessIssuersList: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminCrossAppAccessIssuersListWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List the trusted issuers of Cross App Access
    ApiResponse<AdminCrossAppAccessIssuersListResponse> response = apiInstance.AdminCrossAppAccessIssuersListWithHttpInfo(orgId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessIssuersListWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |

### Return type

[**AdminCrossAppAccessIssuersListResponse**](AdminCrossAppAccessIssuersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Trusted issuers |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admincrossappaccessissuersupdate"></a>
# **AdminCrossAppAccessIssuersUpdate**
> AdminCrossAppAccessIssuersCreateResponse AdminCrossAppAccessIssuersUpdate (string orgId, string issuerId, CrossAppAccessIssuerWrite crossAppAccessIssuerWrite)

Update a trusted issuer of Cross App Access (only the fields that are sent change)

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
    public class AdminCrossAppAccessIssuersUpdateExample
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
            var apiInstance = new AdminCrossAppAccessApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var issuerId = "issuerId_example";  // string | 
            var crossAppAccessIssuerWrite = new CrossAppAccessIssuerWrite(); // CrossAppAccessIssuerWrite | 

            try
            {
                // Update a trusted issuer of Cross App Access (only the fields that are sent change)
                AdminCrossAppAccessIssuersCreateResponse result = apiInstance.AdminCrossAppAccessIssuersUpdate(orgId, issuerId, crossAppAccessIssuerWrite);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessIssuersUpdate: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminCrossAppAccessIssuersUpdateWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Update a trusted issuer of Cross App Access (only the fields that are sent change)
    ApiResponse<AdminCrossAppAccessIssuersCreateResponse> response = apiInstance.AdminCrossAppAccessIssuersUpdateWithHttpInfo(orgId, issuerId, crossAppAccessIssuerWrite);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessIssuersUpdateWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **issuerId** | **string** |  |  |
| **crossAppAccessIssuerWrite** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md) |  |  |

### Return type

[**AdminCrossAppAccessIssuersCreateResponse**](AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |
| **400** | A field is unknown or invalid (details names each one). |  -  |
| **404** | Trusted issuer not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admincrossappaccesspoliciescreate"></a>
# **AdminCrossAppAccessPoliciesCreate**
> AdminCrossAppAccessPoliciesCreateResponse AdminCrossAppAccessPoliciesCreate (string orgId, CrossAppAccessPolicyWrite crossAppAccessPolicyWrite)

Create a Cross App Access grant policy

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
    public class AdminCrossAppAccessPoliciesCreateExample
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
            var apiInstance = new AdminCrossAppAccessApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var crossAppAccessPolicyWrite = new CrossAppAccessPolicyWrite(); // CrossAppAccessPolicyWrite | 

            try
            {
                // Create a Cross App Access grant policy
                AdminCrossAppAccessPoliciesCreateResponse result = apiInstance.AdminCrossAppAccessPoliciesCreate(orgId, crossAppAccessPolicyWrite);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessPoliciesCreate: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminCrossAppAccessPoliciesCreateWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Create a Cross App Access grant policy
    ApiResponse<AdminCrossAppAccessPoliciesCreateResponse> response = apiInstance.AdminCrossAppAccessPoliciesCreateWithHttpInfo(orgId, crossAppAccessPolicyWrite);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessPoliciesCreateWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **crossAppAccessPolicyWrite** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md) |  |  |

### Return type

[**AdminCrossAppAccessPoliciesCreateResponse**](AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **201** | Created |  -  |
| **400** | A field is missing, unknown or invalid (details names each one), or the application already has a policy for this target. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admincrossappaccesspoliciesdelete"></a>
# **AdminCrossAppAccessPoliciesDelete**
> MessageResponse AdminCrossAppAccessPoliciesDelete (string orgId, string policyId)

Delete a Cross App Access grant policy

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
    public class AdminCrossAppAccessPoliciesDeleteExample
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
            var apiInstance = new AdminCrossAppAccessApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var policyId = "policyId_example";  // string | 

            try
            {
                // Delete a Cross App Access grant policy
                MessageResponse result = apiInstance.AdminCrossAppAccessPoliciesDelete(orgId, policyId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessPoliciesDelete: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminCrossAppAccessPoliciesDeleteWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Delete a Cross App Access grant policy
    ApiResponse<MessageResponse> response = apiInstance.AdminCrossAppAccessPoliciesDeleteWithHttpInfo(orgId, policyId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessPoliciesDeleteWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **policyId** | **string** |  |  |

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
| **200** | Deleted |  -  |
| **404** | Grant policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admincrossappaccesspoliciesget"></a>
# **AdminCrossAppAccessPoliciesGet**
> AdminCrossAppAccessPoliciesGetResponse AdminCrossAppAccessPoliciesGet (string orgId, string policyId)

Get a Cross App Access grant policy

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
    public class AdminCrossAppAccessPoliciesGetExample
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
            var apiInstance = new AdminCrossAppAccessApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var policyId = "policyId_example";  // string | 

            try
            {
                // Get a Cross App Access grant policy
                AdminCrossAppAccessPoliciesGetResponse result = apiInstance.AdminCrossAppAccessPoliciesGet(orgId, policyId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessPoliciesGet: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminCrossAppAccessPoliciesGetWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Get a Cross App Access grant policy
    ApiResponse<AdminCrossAppAccessPoliciesGetResponse> response = apiInstance.AdminCrossAppAccessPoliciesGetWithHttpInfo(orgId, policyId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessPoliciesGetWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **policyId** | **string** |  |  |

### Return type

[**AdminCrossAppAccessPoliciesGetResponse**](AdminCrossAppAccessPoliciesGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The policy |  -  |
| **404** | Grant policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admincrossappaccesspolicieslist"></a>
# **AdminCrossAppAccessPoliciesList**
> AdminCrossAppAccessPoliciesListResponse AdminCrossAppAccessPoliciesList (string orgId)

List the Cross App Access grant policies

Which application may obtain identity assertions for which authorization server, newest first.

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
    public class AdminCrossAppAccessPoliciesListExample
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
            var apiInstance = new AdminCrossAppAccessApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 

            try
            {
                // List the Cross App Access grant policies
                AdminCrossAppAccessPoliciesListResponse result = apiInstance.AdminCrossAppAccessPoliciesList(orgId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessPoliciesList: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminCrossAppAccessPoliciesListWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List the Cross App Access grant policies
    ApiResponse<AdminCrossAppAccessPoliciesListResponse> response = apiInstance.AdminCrossAppAccessPoliciesListWithHttpInfo(orgId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessPoliciesListWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |

### Return type

[**AdminCrossAppAccessPoliciesListResponse**](AdminCrossAppAccessPoliciesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Grant policies |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="admincrossappaccesspoliciesupdate"></a>
# **AdminCrossAppAccessPoliciesUpdate**
> AdminCrossAppAccessPoliciesCreateResponse AdminCrossAppAccessPoliciesUpdate (string orgId, string policyId, CrossAppAccessPolicyWrite crossAppAccessPolicyWrite)

Update a Cross App Access grant policy (only the fields that are sent change)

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
    public class AdminCrossAppAccessPoliciesUpdateExample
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
            var apiInstance = new AdminCrossAppAccessApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var policyId = "policyId_example";  // string | 
            var crossAppAccessPolicyWrite = new CrossAppAccessPolicyWrite(); // CrossAppAccessPolicyWrite | 

            try
            {
                // Update a Cross App Access grant policy (only the fields that are sent change)
                AdminCrossAppAccessPoliciesCreateResponse result = apiInstance.AdminCrossAppAccessPoliciesUpdate(orgId, policyId, crossAppAccessPolicyWrite);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessPoliciesUpdate: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the AdminCrossAppAccessPoliciesUpdateWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Update a Cross App Access grant policy (only the fields that are sent change)
    ApiResponse<AdminCrossAppAccessPoliciesCreateResponse> response = apiInstance.AdminCrossAppAccessPoliciesUpdateWithHttpInfo(orgId, policyId, crossAppAccessPolicyWrite);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminCrossAppAccessApi.AdminCrossAppAccessPoliciesUpdateWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **policyId** | **string** |  |  |
| **crossAppAccessPolicyWrite** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md) |  |  |

### Return type

[**AdminCrossAppAccessPoliciesCreateResponse**](AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated |  -  |
| **400** | A field is unknown or invalid (details names each one). |  -  |
| **404** | Grant policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

