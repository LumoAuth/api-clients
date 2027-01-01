# LumoAuth.ApiClient.Api.AdminExternalUserIssuersApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|--------|--------------|-------------|
| [**CheckExternalUserToken**](AdminExternalUserIssuersApi.md#checkexternalusertoken) | **POST** /orgs/{orgId}/api/v1/admin/external-user-issuers/check | Check a token of an identity provider |
| [**CreateExternalUserIssuer**](AdminExternalUserIssuersApi.md#createexternaluserissuer) | **POST** /orgs/{orgId}/api/v1/admin/external-user-issuers | Register an identity provider for users |
| [**DeleteExternalUserIssuer**](AdminExternalUserIssuersApi.md#deleteexternaluserissuer) | **DELETE** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Remove a registered identity provider for users |
| [**GetExternalUserIssuer**](AdminExternalUserIssuersApi.md#getexternaluserissuer) | **GET** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Get a registered identity provider for users |
| [**ListExternalUserIssuers**](AdminExternalUserIssuersApi.md#listexternaluserissuers) | **GET** /orgs/{orgId}/api/v1/admin/external-user-issuers | List the registered identity providers for users |
| [**UpdateExternalUserIssuer**](AdminExternalUserIssuersApi.md#updateexternaluserissuer) | **PATCH** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Change a registered identity provider for users |

<a id="checkexternalusertoken"></a>
# **CheckExternalUserToken**
> AdminAgentsGetResponse CheckExternalUserToken (string orgId, CheckExternalUserTokenRequest checkExternalUserTokenRequest)

Check a token of an identity provider

Runs the checks that the token endpoint makes on a token of a registered identity provider and reports each one. Nothing is stored or changed, no account is created, and the token is not logged. Use a token of a test user. At most 20 checks per minute for one caller.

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
    public class CheckExternalUserTokenExample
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
            var apiInstance = new AdminExternalUserIssuersApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var checkExternalUserTokenRequest = new CheckExternalUserTokenRequest(); // CheckExternalUserTokenRequest | 

            try
            {
                // Check a token of an identity provider
                AdminAgentsGetResponse result = apiInstance.CheckExternalUserToken(orgId, checkExternalUserTokenRequest);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminExternalUserIssuersApi.CheckExternalUserToken: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the CheckExternalUserTokenWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Check a token of an identity provider
    ApiResponse<AdminAgentsGetResponse> response = apiInstance.CheckExternalUserTokenWithHttpInfo(orgId, checkExternalUserTokenRequest);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminExternalUserIssuersApi.CheckExternalUserTokenWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **checkExternalUserTokenRequest** | [**CheckExternalUserTokenRequest**](CheckExternalUserTokenRequest.md) |  |  |

### Return type

[**AdminAgentsGetResponse**](AdminAgentsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The result: accepted, registrationId, registrationName, enabled, checks (each with check, label and state: passed, failed, not_reached or not_asked), failedCheck, fix, and for an accepted token subject, knownUser and expiresInSeconds. |  -  |
| **400** | invalid_request: token is missing, not a string or too long |  -  |
| **404** | No registration has this id, or none has the issuer of the token |  -  |
| **429** | Too many checks; Retry-After says when to try again |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="createexternaluserissuer"></a>
# **CreateExternalUserIssuer**
> CreateExternalUserIssuerResponse CreateExternalUserIssuer (string orgId, CreateExternalUserIssuerRequest createExternalUserIssuerRequest)

Register an identity provider for users

Registers an outside issuer whose tokens prove which user an agent acts for. From then on an agent on the list can exchange a token of that issuer at the token endpoint. The plan sets how many registrations an organization may have. A call with a user token needs a sign-in in the last 10 minutes.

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
    public class CreateExternalUserIssuerExample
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
            var apiInstance = new AdminExternalUserIssuersApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var createExternalUserIssuerRequest = new CreateExternalUserIssuerRequest(); // CreateExternalUserIssuerRequest | 

            try
            {
                // Register an identity provider for users
                CreateExternalUserIssuerResponse result = apiInstance.CreateExternalUserIssuer(orgId, createExternalUserIssuerRequest);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminExternalUserIssuersApi.CreateExternalUserIssuer: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the CreateExternalUserIssuerWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Register an identity provider for users
    ApiResponse<CreateExternalUserIssuerResponse> response = apiInstance.CreateExternalUserIssuerWithHttpInfo(orgId, createExternalUserIssuerRequest);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminExternalUserIssuersApi.CreateExternalUserIssuerWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **createExternalUserIssuerRequest** | [**CreateExternalUserIssuerRequest**](CreateExternalUserIssuerRequest.md) |  |  |

### Return type

[**CreateExternalUserIssuerResponse**](CreateExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **201** | The registration |  -  |
| **400** | invalid_request: a field is missing, unknown or malformed; details.field names it |  -  |
| **403** | forbidden: the list names a scope or an agent that you may not give; feature_not_in_plan or plan_limit_reached: the plan does not allow the registration |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="deleteexternaluserissuer"></a>
# **DeleteExternalUserIssuer**
> DeleteExternalUserIssuerResponse DeleteExternalUserIssuer (string orgId, string id)

Remove a registered identity provider for users

The token endpoint refuses the tokens of this issuer from now on, and the tokens that agents hold for its users are ended. The accounts stay in the users list: no agent can get a token for them, and they cannot sign in. A later registration of the same issuer creates new accounts. A call with a user token needs a sign-in in the last 10 minutes.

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
    public class DeleteExternalUserIssuerExample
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
            var apiInstance = new AdminExternalUserIssuersApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var id = "id_example";  // string | 

            try
            {
                // Remove a registered identity provider for users
                DeleteExternalUserIssuerResponse result = apiInstance.DeleteExternalUserIssuer(orgId, id);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminExternalUserIssuersApi.DeleteExternalUserIssuer: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the DeleteExternalUserIssuerWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Remove a registered identity provider for users
    ApiResponse<DeleteExternalUserIssuerResponse> response = apiInstance.DeleteExternalUserIssuerWithHttpInfo(orgId, id);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminExternalUserIssuersApi.DeleteExternalUserIssuerWithHttpInfo: " + e.Message);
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

[**DeleteExternalUserIssuerResponse**](DeleteExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Removed |  -  |
| **404** | Registration not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="getexternaluserissuer"></a>
# **GetExternalUserIssuer**
> CreateExternalUserIssuerResponse GetExternalUserIssuer (string orgId, string id)

Get a registered identity provider for users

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
    public class GetExternalUserIssuerExample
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
            var apiInstance = new AdminExternalUserIssuersApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var id = "id_example";  // string | 

            try
            {
                // Get a registered identity provider for users
                CreateExternalUserIssuerResponse result = apiInstance.GetExternalUserIssuer(orgId, id);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminExternalUserIssuersApi.GetExternalUserIssuer: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the GetExternalUserIssuerWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Get a registered identity provider for users
    ApiResponse<CreateExternalUserIssuerResponse> response = apiInstance.GetExternalUserIssuerWithHttpInfo(orgId, id);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminExternalUserIssuersApi.GetExternalUserIssuerWithHttpInfo: " + e.Message);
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

[**CreateExternalUserIssuerResponse**](CreateExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The registration |  -  |
| **404** | Registration not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="listexternaluserissuers"></a>
# **ListExternalUserIssuers**
> ListExternalUserIssuersResponse ListExternalUserIssuers (string orgId)

List the registered identity providers for users

Every registration of the organization, newest first, each with the number of accounts that it has created.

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
    public class ListExternalUserIssuersExample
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
            var apiInstance = new AdminExternalUserIssuersApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 

            try
            {
                // List the registered identity providers for users
                ListExternalUserIssuersResponse result = apiInstance.ListExternalUserIssuers(orgId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminExternalUserIssuersApi.ListExternalUserIssuers: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the ListExternalUserIssuersWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // List the registered identity providers for users
    ApiResponse<ListExternalUserIssuersResponse> response = apiInstance.ListExternalUserIssuersWithHttpInfo(orgId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminExternalUserIssuersApi.ListExternalUserIssuersWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |

### Return type

[**ListExternalUserIssuersResponse**](ListExternalUserIssuersResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The registrations |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="updateexternaluserissuer"></a>
# **UpdateExternalUserIssuer**
> UpdateExternalUserIssuerResponse UpdateExternalUserIssuer (string orgId, string id, UpdateExternalUserIssuerRequest updateExternalUserIssuerRequest)

Change a registered identity provider for users

Changes the fields that you send; the others keep their value. The issuer cannot be changed. A change of the keys, audiences, authorized parties, required claims or scopes, and switching the registration off, end the tokens that agents hold for its users. Removing an agent ends the tokens of that agent. Switching a registration on needs the plan feature; every other change does not. A call with a user token needs a sign-in in the last 10 minutes.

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
    public class UpdateExternalUserIssuerExample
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
            var apiInstance = new AdminExternalUserIssuersApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var id = "id_example";  // string | 
            var updateExternalUserIssuerRequest = new UpdateExternalUserIssuerRequest(); // UpdateExternalUserIssuerRequest | 

            try
            {
                // Change a registered identity provider for users
                UpdateExternalUserIssuerResponse result = apiInstance.UpdateExternalUserIssuer(orgId, id, updateExternalUserIssuerRequest);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling AdminExternalUserIssuersApi.UpdateExternalUserIssuer: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the UpdateExternalUserIssuerWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Change a registered identity provider for users
    ApiResponse<UpdateExternalUserIssuerResponse> response = apiInstance.UpdateExternalUserIssuerWithHttpInfo(orgId, id, updateExternalUserIssuerRequest);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling AdminExternalUserIssuersApi.UpdateExternalUserIssuerWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **id** | **string** |  |  |
| **updateExternalUserIssuerRequest** | [**UpdateExternalUserIssuerRequest**](UpdateExternalUserIssuerRequest.md) |  |  |

### Return type

[**UpdateExternalUserIssuerResponse**](UpdateExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The registration, the parts that changed and the number of tokens that were ended |  -  |
| **400** | invalid_request: a field is unknown or malformed; details.field names it |  -  |
| **403** | forbidden: the change names a scope or an agent that you may not give; feature_not_in_plan: switching on needs the plan feature; plan_limit_reached: switching on needs a free place of the plan&#39;s number of registrations |  -  |
| **404** | Registration not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

