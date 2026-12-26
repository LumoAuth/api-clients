# LumoAuth.ApiClient.Api.McpApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|--------|--------------|-------------|
| [**GetProtectedResourceMetadata**](McpApi.md#getprotectedresourcemetadata) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-protected-resource/mcp/{serverId} | MCP server protected resource metadata (RFC 9728) |
| [**GetProtectedResourceMetadataRoot**](McpApi.md#getprotectedresourcemetadataroot) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-protected-resource | Organization-level protected resource metadata (RFC 9728) |
| [**GetServer**](McpApi.md#getserver) | **GET** /orgs/{orgId}/api/v1/mcp/servers/{serverId} | REST API: Get a specific MCP server. |
| [**GetServerChallenge**](McpApi.md#getserverchallenge) | **GET** /orgs/{orgId}/api/v1/mcp/{serverId}/challenge | Simulated MCP server authorization challenge |
| [**ListServers**](McpApi.md#listservers) | **GET** /orgs/{orgId}/api/v1/mcp/servers | REST API: List MCP servers for a tenant. |
| [**McpServerRuntimeConfig**](McpApi.md#mcpserverruntimeconfig) | **GET** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/config | Runtime configuration of an MCP server (server key) |
| [**McpServerRuntimeEvents**](McpApi.md#mcpserverruntimeevents) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/events | Report refused requests and the outcomes of tool calls (server key) |
| [**McpServerRuntimeTokenStatus**](McpApi.md#mcpserverruntimetokenstatus) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/token-status | Whether an access token may still be used at an MCP server (server key) |
| [**McpServerRuntimeTools**](McpApi.md#mcpserverruntimetools) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/tools | Report the tools that an MCP server serves (server key) |
| [**McpServerToolAuthorize**](McpApi.md#mcpservertoolauthorize) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/tools/authorize | Per-tool authorization for an MCP server (server credential) |
| [**PostServerChallenge**](McpApi.md#postserverchallenge) | **POST** /orgs/{orgId}/api/v1/mcp/{serverId}/challenge | Simulated MCP server authorization challenge (POST) |

<a id="getprotectedresourcemetadata"></a>
# **GetProtectedResourceMetadata**
> ProtectedResourceMetadata GetProtectedResourceMetadata (string orgId, string serverId)

MCP server protected resource metadata (RFC 9728)

Public discovery document for one MCP server, served both under the organization prefix and at the root-level well-known suffix form (MCP 2026-07-28). Cacheable for one minute (Cache-Control: public, max-age=60).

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
    public class GetProtectedResourceMetadataExample
    {
        public static void Main()
        {
            Configuration config = new Configuration();
            config.BasePath = "https://app.lumoauth.dev";
            // create instances of HttpClient, HttpClientHandler to be reused later with different Api classes
            HttpClientHandler httpClientHandler = new HttpClientHandler { AllowAutoRedirect = false };
            HttpClient httpClient = new HttpClient(httpClientHandler);
            var apiInstance = new McpApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var serverId = "serverId_example";  // string | 

            try
            {
                // MCP server protected resource metadata (RFC 9728)
                ProtectedResourceMetadata result = apiInstance.GetProtectedResourceMetadata(orgId, serverId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling McpApi.GetProtectedResourceMetadata: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the GetProtectedResourceMetadataWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // MCP server protected resource metadata (RFC 9728)
    ApiResponse<ProtectedResourceMetadata> response = apiInstance.GetProtectedResourceMetadataWithHttpInfo(orgId, serverId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling McpApi.GetProtectedResourceMetadataWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **serverId** | **string** |  |  |

### Return type

[**ProtectedResourceMetadata**](ProtectedResourceMetadata.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Protected resource metadata. scopes_supported only when the server declares scopes; the dpop_* members only when the server requires DPoP-bound tokens. Any additional admin-supplied metadata fields are merged in (they can never override resource, authorization_servers, bearer_methods_supported or scopes_supported). |  -  |
| **404** | not_found — unknown organization, unknown / inactive MCP server, or an MCP server that checks no token (Public or stdio): such a server has no protected resource metadata. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="getprotectedresourcemetadataroot"></a>
# **GetProtectedResourceMetadataRoot**
> GetProtectedResourceMetadataRoot200Response GetProtectedResourceMetadataRoot (string orgId)

Organization-level protected resource metadata (RFC 9728)

Root fallback: with exactly one protected MCP server its metadata document is returned directly; with several, a list of resources pointing at their per-server metadata URLs. Public and cacheable (one server: max-age=60; a list: max-age=3600).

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
    public class GetProtectedResourceMetadataRootExample
    {
        public static void Main()
        {
            Configuration config = new Configuration();
            config.BasePath = "https://app.lumoauth.dev";
            // create instances of HttpClient, HttpClientHandler to be reused later with different Api classes
            HttpClientHandler httpClientHandler = new HttpClientHandler { AllowAutoRedirect = false };
            HttpClient httpClient = new HttpClient(httpClientHandler);
            var apiInstance = new McpApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 

            try
            {
                // Organization-level protected resource metadata (RFC 9728)
                GetProtectedResourceMetadataRoot200Response result = apiInstance.GetProtectedResourceMetadataRoot(orgId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling McpApi.GetProtectedResourceMetadataRoot: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the GetProtectedResourceMetadataRootWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Organization-level protected resource metadata (RFC 9728)
    ApiResponse<GetProtectedResourceMetadataRoot200Response> response = apiInstance.GetProtectedResourceMetadataRootWithHttpInfo(orgId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling McpApi.GetProtectedResourceMetadataRootWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |

### Return type

[**GetProtectedResourceMetadataRoot200Response**](GetProtectedResourceMetadataRoot200Response.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Either a single server&#39;s protected resource metadata (same shape as the per-server endpoint) or a resource list. |  -  |
| **404** | not_found — unknown organization, or no protected MCP servers configured. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="getserver"></a>
# **GetServer**
> GetServerResponse GetServer (string orgId, string serverId)

REST API: Get a specific MCP server.

Management endpoint — requires tenant admin authentication.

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
    public class GetServerExample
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
            var apiInstance = new McpApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var serverId = "serverId_example";  // string | 

            try
            {
                // REST API: Get a specific MCP server.
                GetServerResponse result = apiInstance.GetServer(orgId, serverId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling McpApi.GetServer: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the GetServerWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // REST API: Get a specific MCP server.
    ApiResponse<GetServerResponse> response = apiInstance.GetServerWithHttpInfo(orgId, serverId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling McpApi.GetServerWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **serverId** | **string** |  |  |

### Return type

[**GetServerResponse**](GetServerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | A single MCP server with discovery metadata. |  -  |
| **403** | Caller lacks the agents.view permission. |  -  |
| **404** | Organization or MCP server not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="getserverchallenge"></a>
# **GetServerChallenge**
> GetServerChallengeResponse GetServerChallenge (string orgId, string serverId)

Simulated MCP server authorization challenge

Test endpoint that behaves like the MCP server's protected endpoint: validates the presented Bearer / DPoP access token (audience, scopes, DPoP binding) or answers the MCP-spec 401 challenge pointing at the protected resource metadata.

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
    public class GetServerChallengeExample
    {
        public static void Main()
        {
            Configuration config = new Configuration();
            config.BasePath = "https://app.lumoauth.dev";
            // Configure Bearer token for authorization: BearerAuth
            config.AccessToken = "YOUR_BEARER_TOKEN";

            // create instances of HttpClient, HttpClientHandler to be reused later with different Api classes
            HttpClientHandler httpClientHandler = new HttpClientHandler { AllowAutoRedirect = false };
            HttpClient httpClient = new HttpClient(httpClientHandler);
            var apiInstance = new McpApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var serverId = "serverId_example";  // string | 

            try
            {
                // Simulated MCP server authorization challenge
                GetServerChallengeResponse result = apiInstance.GetServerChallenge(orgId, serverId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling McpApi.GetServerChallenge: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the GetServerChallengeWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Simulated MCP server authorization challenge
    ApiResponse<GetServerChallengeResponse> response = apiInstance.GetServerChallengeWithHttpInfo(orgId, serverId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling McpApi.GetServerChallengeWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **serverId** | **string** |  |  |

### Return type

[**GetServerChallengeResponse**](GetServerChallengeResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The access token is valid for this MCP server, or the server checks no token. |  -  |
| **400** | invalid_scope — the &#x60;scope&#x60; parameter holds a value that is not a scope token (RFC 6749 section 3.3). The value is not repeated. |  -  |
| **401** | unauthorized / invalid_token with the MCP WWW-Authenticate challenge (resource_metadata, and scope whenever the server has scopes: its basic scopes, or its whole scope list when it names no basic scopes; never offline_access). A token is also invalid when the account, agent or application it was issued to is no longer active. |  * WWW-Authenticate -  <br>  |
| **403** | insufficient_scope — the token lacks required scopes (listed in scope and in WWW-Authenticate). |  * WWW-Authenticate -  <br>  |
| **404** | not_found — unknown organization, or unknown / inactive MCP server. |  -  |
| **429** | too_many_requests (Retry-After header). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="listservers"></a>
# **ListServers**
> ListServersResponse ListServers (string orgId)

REST API: List MCP servers for a tenant.

Management endpoint — requires tenant admin authentication.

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
    public class ListServersExample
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
            var apiInstance = new McpApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 

            try
            {
                // REST API: List MCP servers for a tenant.
                ListServersResponse result = apiInstance.ListServers(orgId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling McpApi.ListServers: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the ListServersWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // REST API: List MCP servers for a tenant.
    ApiResponse<ListServersResponse> response = apiInstance.ListServersWithHttpInfo(orgId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling McpApi.ListServersWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |

### Return type

[**ListServersResponse**](ListServersResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | List of active MCP servers for the organization. |  -  |
| **403** | Caller lacks the agents.view permission. |  -  |
| **404** | Organization not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="mcpserverruntimeconfig"></a>
# **McpServerRuntimeConfig**
> McpServerRuntimeConfigResponse McpServerRuntimeConfig (string orgId, string serverId)

Runtime configuration of an MCP server (server key)

Called by the MCP server with an assertion signed by its server key. Returns the registration as it is now (status, Require DPoP, scopes), how long a stop check may be reused, the rules for per-tool grants and the approved tool definitions. The LumoAuth MCP packages read it at start-up and every 60 seconds, so a changed setting applies without a restart.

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
    public class McpServerRuntimeConfigExample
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
            var apiInstance = new McpApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var serverId = "serverId_example";  // string | 

            try
            {
                // Runtime configuration of an MCP server (server key)
                McpServerRuntimeConfigResponse result = apiInstance.McpServerRuntimeConfig(orgId, serverId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling McpApi.McpServerRuntimeConfig: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the McpServerRuntimeConfigWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Runtime configuration of an MCP server (server key)
    ApiResponse<McpServerRuntimeConfigResponse> response = apiInstance.McpServerRuntimeConfigWithHttpInfo(orgId, serverId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling McpApi.McpServerRuntimeConfigWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **serverId** | **string** |  |  |

### Return type

[**McpServerRuntimeConfigResponse**](McpServerRuntimeConfigResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The configuration. |  -  |
| **401** | invalid_server_key |  -  |
| **404** | not_found: unknown organization |  -  |
| **429** | too_many_requests (Retry-After header) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="mcpserverruntimeevents"></a>
# **McpServerRuntimeEvents**
> McpServerRuntimeEventsResponse McpServerRuntimeEvents (string orgId, string serverId, McpServerRuntimeEventsRequest mcpServerRuntimeEventsRequest)

Report refused requests and the outcomes of tool calls (server key)

Called by the MCP server with an assertion signed by its server key; the assertion is accepted once. Two kinds of event. `request_refused` is a count of requests that the server refused by itself (no token, an invalid token, a tool that is not approved), so that the refusal appears in the audit log. `tool_outcome` says what happened to a tool call that LumoAuth allowed: it names the `action_id` from the response header `Lumo-Action-Id` of the decision and is stored as an action record with `reported.by = mcp_server`. An outcome is accepted only for a decision that allowed a call of this tool at this server. No caller data, arguments, results or error messages are accepted. At most 100 events per call, of which at most 20 `request_refused`.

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
    public class McpServerRuntimeEventsExample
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
            var apiInstance = new McpApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var serverId = "serverId_example";  // string | 
            var mcpServerRuntimeEventsRequest = new McpServerRuntimeEventsRequest(); // McpServerRuntimeEventsRequest | 

            try
            {
                // Report refused requests and the outcomes of tool calls (server key)
                McpServerRuntimeEventsResponse result = apiInstance.McpServerRuntimeEvents(orgId, serverId, mcpServerRuntimeEventsRequest);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling McpApi.McpServerRuntimeEvents: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the McpServerRuntimeEventsWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Report refused requests and the outcomes of tool calls (server key)
    ApiResponse<McpServerRuntimeEventsResponse> response = apiInstance.McpServerRuntimeEventsWithHttpInfo(orgId, serverId, mcpServerRuntimeEventsRequest);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling McpApi.McpServerRuntimeEventsWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **serverId** | **string** |  |  |
| **mcpServerRuntimeEventsRequest** | [**McpServerRuntimeEventsRequest**](McpServerRuntimeEventsRequest.md) |  |  |

### Return type

[**McpServerRuntimeEventsResponse**](McpServerRuntimeEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **202** | Recorded. |  -  |
| **400** | invalid_request |  -  |
| **401** | invalid_server_key, or assertion_used: this assertion was sent before. Sign a new one for each request. |  -  |
| **429** | too_many_requests (Retry-After header) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="mcpserverruntimetokenstatus"></a>
# **McpServerRuntimeTokenStatus**
> McpServerRuntimeTokenStatusResponse McpServerRuntimeTokenStatus (string orgId, string serverId, McpServerRuntimeTokenStatusRequest mcpServerRuntimeTokenStatusRequest)

Whether an access token may still be used at an MCP server (server key)

The stop check. Called by the MCP server with an assertion signed by its server key, for an access token that a caller presented to it. LumoAuth answers whether the token is still valid for this server and whether the account, the agent and the application that it names are still active. The MCP packages ask before a state-changing tool runs and reuse a positive answer for at most 5 seconds (60 seconds for read-only calls).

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
    public class McpServerRuntimeTokenStatusExample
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
            var apiInstance = new McpApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var serverId = "serverId_example";  // string | 
            var mcpServerRuntimeTokenStatusRequest = new McpServerRuntimeTokenStatusRequest(); // McpServerRuntimeTokenStatusRequest | 

            try
            {
                // Whether an access token may still be used at an MCP server (server key)
                McpServerRuntimeTokenStatusResponse result = apiInstance.McpServerRuntimeTokenStatus(orgId, serverId, mcpServerRuntimeTokenStatusRequest);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling McpApi.McpServerRuntimeTokenStatus: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the McpServerRuntimeTokenStatusWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Whether an access token may still be used at an MCP server (server key)
    ApiResponse<McpServerRuntimeTokenStatusResponse> response = apiInstance.McpServerRuntimeTokenStatusWithHttpInfo(orgId, serverId, mcpServerRuntimeTokenStatusRequest);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling McpApi.McpServerRuntimeTokenStatusWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **serverId** | **string** |  |  |
| **mcpServerRuntimeTokenStatusRequest** | [**McpServerRuntimeTokenStatusRequest**](McpServerRuntimeTokenStatusRequest.md) |  |  |

### Return type

[**McpServerRuntimeTokenStatusResponse**](McpServerRuntimeTokenStatusResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The answer. |  -  |
| **400** | invalid_request |  -  |
| **401** | invalid_server_key |  -  |
| **429** | too_many_requests (Retry-After header) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="mcpserverruntimetools"></a>
# **McpServerRuntimeTools**
> McpServerRuntimeToolsResponse McpServerRuntimeTools (string orgId, string serverId, McpServerRuntimeToolsRequest mcpServerRuntimeToolsRequest)

Report the tools that an MCP server serves (server key)

Called by the MCP server with an assertion signed by its server key. LumoAuth stores each definition, computes its hash and compares it with the approved one. The first complete report of a server pins what it lists. After that a new tool or a changed definition waits for an administrator; this call cannot approve anything. At most 500 tools, 64 KiB per definition, 2 MiB per request and 20 reports a minute per server.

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
    public class McpServerRuntimeToolsExample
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
            var apiInstance = new McpApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var serverId = "serverId_example";  // string | 
            var mcpServerRuntimeToolsRequest = new McpServerRuntimeToolsRequest(); // McpServerRuntimeToolsRequest | 

            try
            {
                // Report the tools that an MCP server serves (server key)
                McpServerRuntimeToolsResponse result = apiInstance.McpServerRuntimeTools(orgId, serverId, mcpServerRuntimeToolsRequest);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling McpApi.McpServerRuntimeTools: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the McpServerRuntimeToolsWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Report the tools that an MCP server serves (server key)
    ApiResponse<McpServerRuntimeToolsResponse> response = apiInstance.McpServerRuntimeToolsWithHttpInfo(orgId, serverId, mcpServerRuntimeToolsRequest);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling McpApi.McpServerRuntimeToolsWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **serverId** | **string** |  |  |
| **mcpServerRuntimeToolsRequest** | [**McpServerRuntimeToolsRequest**](McpServerRuntimeToolsRequest.md) |  |  |

### Return type

[**McpServerRuntimeToolsResponse**](McpServerRuntimeToolsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | What LumoAuth recorded for each tool. |  -  |
| **400** | invalid_request: the body is not a JSON object with a tools list |  -  |
| **401** | invalid_server_key, or assertion_used: this assertion was sent before. Sign a new one for each request. |  -  |
| **403** | server_inactive: the MCP server is switched off |  -  |
| **413** | request_too_large |  -  |
| **429** | too_many_requests (Retry-After header) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="mcpservertoolauthorize"></a>
# **McpServerToolAuthorize**
> McpServerToolAuthorizeResponse McpServerToolAuthorize (string orgId, string serverId, McpServerToolAuthorizeRequest mcpServerToolAuthorizeRequest)

Per-tool authorization for an MCP server (server credential)

Called by the MCP server as itself: with an assertion signed by its server key, or with its own client-credentials access token (scope mcp:authorize; the client must be listed in the server's tool_authorizer_client_ids). The body names the caller that the server already verified. The server never forwards the caller's token. With `tool` the call decides one tool, writes an audit entry and counts the call against the limit rules for the action `mcp:<server id>:<tool>` when an agent makes it; the response header `Lumo-Action-Id` names the decision. An assertion of the server key is accepted once on this form. With `tools` (at most 200 names) it decides several for a tool list, counts nothing and writes at most one audit entry in ten minutes about the tools that were left out.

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
    public class McpServerToolAuthorizeExample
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
            var apiInstance = new McpApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var serverId = "serverId_example";  // string | 
            var mcpServerToolAuthorizeRequest = new McpServerToolAuthorizeRequest(); // McpServerToolAuthorizeRequest | 

            try
            {
                // Per-tool authorization for an MCP server (server credential)
                McpServerToolAuthorizeResponse result = apiInstance.McpServerToolAuthorize(orgId, serverId, mcpServerToolAuthorizeRequest);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling McpApi.McpServerToolAuthorize: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the McpServerToolAuthorizeWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Per-tool authorization for an MCP server (server credential)
    ApiResponse<McpServerToolAuthorizeResponse> response = apiInstance.McpServerToolAuthorizeWithHttpInfo(orgId, serverId, mcpServerToolAuthorizeRequest);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling McpApi.McpServerToolAuthorizeWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **serverId** | **string** |  |  |
| **mcpServerToolAuthorizeRequest** | [**McpServerToolAuthorizeRequest**](McpServerToolAuthorizeRequest.md) |  |  |

### Return type

[**McpServerToolAuthorizeResponse**](McpServerToolAuthorizeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Allowed (single form), or the decisions (list form). |  -  |
| **400** | invalid_request — malformed subject, tool, actor, amount, on_behalf_of or task_id (&#x60;field&#x60; names the member). |  -  |
| **401** | invalid_token / invalid_server_key — no valid credential of this MCP server. assertion_used — the single form received an assertion that was sent before. |  -  |
| **403** | Denied (allowed&#x3D;false; with reason limit_exceeded also limit, retry_after, message and the Retry-After header), or insufficient_scope / not an authorizer client of this server. |  -  |
| **503** | temporarily_unavailable — a limit rule could not be counted. Do not run the tool. |  -  |
| **404** | not_found — unknown organization, or unknown / inactive MCP server. |  -  |
| **429** | too_many_requests (Retry-After header). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

<a id="postserverchallenge"></a>
# **PostServerChallenge**
> GetServerChallengeResponse PostServerChallenge (string orgId, string serverId)

Simulated MCP server authorization challenge (POST)

Identical to GET; the HTTP method is only recorded in the audit trail.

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
    public class PostServerChallengeExample
    {
        public static void Main()
        {
            Configuration config = new Configuration();
            config.BasePath = "https://app.lumoauth.dev";
            // Configure Bearer token for authorization: BearerAuth
            config.AccessToken = "YOUR_BEARER_TOKEN";

            // create instances of HttpClient, HttpClientHandler to be reused later with different Api classes
            HttpClientHandler httpClientHandler = new HttpClientHandler { AllowAutoRedirect = false };
            HttpClient httpClient = new HttpClient(httpClientHandler);
            var apiInstance = new McpApi(httpClient, config, httpClientHandler);
            var orgId = "orgId_example";  // string | 
            var serverId = "serverId_example";  // string | 

            try
            {
                // Simulated MCP server authorization challenge (POST)
                GetServerChallengeResponse result = apiInstance.PostServerChallenge(orgId, serverId);
                Debug.WriteLine(result);
            }
            catch (ApiException  e)
            {
                Debug.Print("Exception when calling McpApi.PostServerChallenge: " + e.Message);
                Debug.Print("Status Code: " + e.ErrorCode);
                Debug.Print(e.StackTrace);
            }
        }
    }
}
```

#### Using the PostServerChallengeWithHttpInfo variant
This returns an ApiResponse object which contains the response data, status code and headers.

```csharp
try
{
    // Simulated MCP server authorization challenge (POST)
    ApiResponse<GetServerChallengeResponse> response = apiInstance.PostServerChallengeWithHttpInfo(orgId, serverId);
    Debug.Write("Status Code: " + response.StatusCode);
    Debug.Write("Response Headers: " + response.Headers);
    Debug.Write("Response Body: " + response.Data);
}
catch (ApiException e)
{
    Debug.Print("Exception when calling McpApi.PostServerChallengeWithHttpInfo: " + e.Message);
    Debug.Print("Status Code: " + e.ErrorCode);
    Debug.Print(e.StackTrace);
}
```

### Parameters

| Name | Type | Description | Notes |
|------|------|-------------|-------|
| **orgId** | **string** |  |  |
| **serverId** | **string** |  |  |

### Return type

[**GetServerChallengeResponse**](GetServerChallengeResponse.md)

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The access token is valid for this MCP server, or the server checks no token. |  -  |
| **400** | invalid_scope — the &#x60;scope&#x60; parameter holds a value that is not a scope token (RFC 6749 section 3.3). The value is not repeated. |  -  |
| **401** | unauthorized / invalid_token with the MCP WWW-Authenticate challenge (resource_metadata, and scope whenever the server has scopes: its basic scopes, or its whole scope list when it names no basic scopes; never offline_access). A token is also invalid when the account, agent or application it was issued to is no longer active. |  * WWW-Authenticate -  <br>  |
| **403** | insufficient_scope — the token lacks required scopes (listed in scope and in WWW-Authenticate). |  * WWW-Authenticate -  <br>  |
| **404** | not_found — unknown organization, or unknown / inactive MCP server. |  -  |
| **429** | too_many_requests (Retry-After header). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

