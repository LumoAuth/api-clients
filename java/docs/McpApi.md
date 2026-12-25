# McpApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**getProtectedResourceMetadata**](McpApi.md#getProtectedResourceMetadata) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-protected-resource/mcp/{serverId} | MCP server protected resource metadata (RFC 9728) |
| [**getProtectedResourceMetadataRoot**](McpApi.md#getProtectedResourceMetadataRoot) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-protected-resource | Organization-level protected resource metadata (RFC 9728) |
| [**getServer**](McpApi.md#getServer) | **GET** /orgs/{orgId}/api/v1/mcp/servers/{serverId} | REST API: Get a specific MCP server. |
| [**getServerChallenge**](McpApi.md#getServerChallenge) | **GET** /orgs/{orgId}/api/v1/mcp/{serverId}/challenge | Simulated MCP server authorization challenge |
| [**listServers**](McpApi.md#listServers) | **GET** /orgs/{orgId}/api/v1/mcp/servers | REST API: List MCP servers for a tenant. |
| [**mcpServerRuntimeConfig**](McpApi.md#mcpServerRuntimeConfig) | **GET** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/config | Runtime configuration of an MCP server (server key) |
| [**mcpServerRuntimeEvents**](McpApi.md#mcpServerRuntimeEvents) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/events | Report refused requests and the outcomes of tool calls (server key) |
| [**mcpServerRuntimeTokenStatus**](McpApi.md#mcpServerRuntimeTokenStatus) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/token-status | Whether an access token may still be used at an MCP server (server key) |
| [**mcpServerRuntimeTools**](McpApi.md#mcpServerRuntimeTools) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/runtime/tools | Report the tools that an MCP server serves (server key) |
| [**mcpServerToolAuthorize**](McpApi.md#mcpServerToolAuthorize) | **POST** /orgs/{orgId}/api/v1/mcp/servers/{serverId}/tools/authorize | Per-tool authorization for an MCP server (server credential) |
| [**postServerChallenge**](McpApi.md#postServerChallenge) | **POST** /orgs/{orgId}/api/v1/mcp/{serverId}/challenge | Simulated MCP server authorization challenge (POST) |


<a id="getProtectedResourceMetadata"></a>
# **getProtectedResourceMetadata**
> ProtectedResourceMetadata getProtectedResourceMetadata(orgId, serverId)

MCP server protected resource metadata (RFC 9728)

Public discovery document for one MCP server, served both under the organization prefix and at the root-level well-known suffix form (MCP 2026-07-28). Cacheable for one minute (Cache-Control: public, max-age&#x3D;60).

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.McpApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    McpApi apiInstance = new McpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    try {
      ProtectedResourceMetadata result = apiInstance.getProtectedResourceMetadata(orgId, serverId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling McpApi#getProtectedResourceMetadata");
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
| **serverId** | **String**|  | |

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

<a id="getProtectedResourceMetadataRoot"></a>
# **getProtectedResourceMetadataRoot**
> GetProtectedResourceMetadataRoot200Response getProtectedResourceMetadataRoot(orgId)

Organization-level protected resource metadata (RFC 9728)

Root fallback: with exactly one protected MCP server its metadata document is returned directly; with several, a list of resources pointing at their per-server metadata URLs. Public and cacheable (one server: max-age&#x3D;60; a list: max-age&#x3D;3600).

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.McpApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    McpApi apiInstance = new McpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      GetProtectedResourceMetadataRoot200Response result = apiInstance.getProtectedResourceMetadataRoot(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling McpApi#getProtectedResourceMetadataRoot");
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

<a id="getServer"></a>
# **getServer**
> GetServerResponse getServer(orgId, serverId)

REST API: Get a specific MCP server.

Management endpoint — requires tenant admin authentication.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.McpApi;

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

    McpApi apiInstance = new McpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    try {
      GetServerResponse result = apiInstance.getServer(orgId, serverId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling McpApi#getServer");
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
| **serverId** | **String**|  | |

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

<a id="getServerChallenge"></a>
# **getServerChallenge**
> GetServerChallengeResponse getServerChallenge(orgId, serverId)

Simulated MCP server authorization challenge

Test endpoint that behaves like the MCP server&#39;s protected endpoint: validates the presented Bearer / DPoP access token (audience, scopes, DPoP binding) or answers the MCP-spec 401 challenge pointing at the protected resource metadata.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.McpApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure HTTP bearer authorization: BearerAuth
    HttpBearerAuth BearerAuth = (HttpBearerAuth) defaultClient.getAuthentication("BearerAuth");
    BearerAuth.setBearerToken("BEARER TOKEN");

    McpApi apiInstance = new McpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    try {
      GetServerChallengeResponse result = apiInstance.getServerChallenge(orgId, serverId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling McpApi#getServerChallenge");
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
| **serverId** | **String**|  | |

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

<a id="listServers"></a>
# **listServers**
> ListServersResponse listServers(orgId)

REST API: List MCP servers for a tenant.

Management endpoint — requires tenant admin authentication.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.McpApi;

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

    McpApi apiInstance = new McpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      ListServersResponse result = apiInstance.listServers(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling McpApi#listServers");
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

<a id="mcpServerRuntimeConfig"></a>
# **mcpServerRuntimeConfig**
> McpServerRuntimeConfigResponse mcpServerRuntimeConfig(orgId, serverId)

Runtime configuration of an MCP server (server key)

Called by the MCP server with an assertion signed by its server key. Returns the registration as it is now (status, Require DPoP, scopes), how long a stop check may be reused, the rules for per-tool grants and the approved tool definitions. The LumoAuth MCP packages read it at start-up and every 60 seconds, so a changed setting applies without a restart.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.McpApi;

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

    McpApi apiInstance = new McpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    try {
      McpServerRuntimeConfigResponse result = apiInstance.mcpServerRuntimeConfig(orgId, serverId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling McpApi#mcpServerRuntimeConfig");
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
| **serverId** | **String**|  | |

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

<a id="mcpServerRuntimeEvents"></a>
# **mcpServerRuntimeEvents**
> McpServerRuntimeEventsResponse mcpServerRuntimeEvents(orgId, serverId, mcpServerRuntimeEventsRequest)

Report refused requests and the outcomes of tool calls (server key)

Called by the MCP server with an assertion signed by its server key; the assertion is accepted once. Two kinds of event. &#x60;request_refused&#x60; is a count of requests that the server refused by itself (no token, an invalid token, a tool that is not approved), so that the refusal appears in the audit log. &#x60;tool_outcome&#x60; says what happened to a tool call that LumoAuth allowed: it names the &#x60;action_id&#x60; from the response header &#x60;Lumo-Action-Id&#x60; of the decision and is stored as an action record with &#x60;reported.by &#x3D; mcp_server&#x60;. An outcome is accepted only for a decision that allowed a call of this tool at this server. No caller data, arguments, results or error messages are accepted. At most 100 events per call, of which at most 20 &#x60;request_refused&#x60;.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.McpApi;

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

    McpApi apiInstance = new McpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    McpServerRuntimeEventsRequest mcpServerRuntimeEventsRequest = new McpServerRuntimeEventsRequest(); // McpServerRuntimeEventsRequest | 
    try {
      McpServerRuntimeEventsResponse result = apiInstance.mcpServerRuntimeEvents(orgId, serverId, mcpServerRuntimeEventsRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling McpApi#mcpServerRuntimeEvents");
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
| **serverId** | **String**|  | |
| **mcpServerRuntimeEventsRequest** | [**McpServerRuntimeEventsRequest**](McpServerRuntimeEventsRequest.md)|  | |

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

<a id="mcpServerRuntimeTokenStatus"></a>
# **mcpServerRuntimeTokenStatus**
> McpServerRuntimeTokenStatusResponse mcpServerRuntimeTokenStatus(orgId, serverId, mcpServerRuntimeTokenStatusRequest)

Whether an access token may still be used at an MCP server (server key)

The stop check. Called by the MCP server with an assertion signed by its server key, for an access token that a caller presented to it. LumoAuth answers whether the token is still valid for this server and whether the account, the agent and the application that it names are still active. The MCP packages ask before a state-changing tool runs and reuse a positive answer for at most 5 seconds (60 seconds for read-only calls).

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.McpApi;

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

    McpApi apiInstance = new McpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    McpServerRuntimeTokenStatusRequest mcpServerRuntimeTokenStatusRequest = new McpServerRuntimeTokenStatusRequest(); // McpServerRuntimeTokenStatusRequest | 
    try {
      McpServerRuntimeTokenStatusResponse result = apiInstance.mcpServerRuntimeTokenStatus(orgId, serverId, mcpServerRuntimeTokenStatusRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling McpApi#mcpServerRuntimeTokenStatus");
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
| **serverId** | **String**|  | |
| **mcpServerRuntimeTokenStatusRequest** | [**McpServerRuntimeTokenStatusRequest**](McpServerRuntimeTokenStatusRequest.md)|  | |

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

<a id="mcpServerRuntimeTools"></a>
# **mcpServerRuntimeTools**
> McpServerRuntimeToolsResponse mcpServerRuntimeTools(orgId, serverId, mcpServerRuntimeToolsRequest)

Report the tools that an MCP server serves (server key)

Called by the MCP server with an assertion signed by its server key. LumoAuth stores each definition, computes its hash and compares it with the approved one. The first complete report of a server pins what it lists. After that a new tool or a changed definition waits for an administrator; this call cannot approve anything. At most 500 tools, 64 KiB per definition, 2 MiB per request and 20 reports a minute per server.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.McpApi;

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

    McpApi apiInstance = new McpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    McpServerRuntimeToolsRequest mcpServerRuntimeToolsRequest = new McpServerRuntimeToolsRequest(); // McpServerRuntimeToolsRequest | 
    try {
      McpServerRuntimeToolsResponse result = apiInstance.mcpServerRuntimeTools(orgId, serverId, mcpServerRuntimeToolsRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling McpApi#mcpServerRuntimeTools");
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
| **serverId** | **String**|  | |
| **mcpServerRuntimeToolsRequest** | [**McpServerRuntimeToolsRequest**](McpServerRuntimeToolsRequest.md)|  | |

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

<a id="mcpServerToolAuthorize"></a>
# **mcpServerToolAuthorize**
> McpServerToolAuthorizeResponse mcpServerToolAuthorize(orgId, serverId, mcpServerToolAuthorizeRequest)

Per-tool authorization for an MCP server (server credential)

Called by the MCP server as itself: with an assertion signed by its server key, or with its own client-credentials access token (scope mcp:authorize; the client must be listed in the server&#39;s tool_authorizer_client_ids). The body names the caller that the server already verified. The server never forwards the caller&#39;s token. With &#x60;tool&#x60; the call decides one tool, writes an audit entry and counts the call against the limit rules for the action &#x60;mcp:&lt;server id&gt;:&lt;tool&gt;&#x60; when an agent makes it; the response header &#x60;Lumo-Action-Id&#x60; names the decision. An assertion of the server key is accepted once on this form. With &#x60;tools&#x60; (at most 200 names) it decides several for a tool list, counts nothing and writes at most one audit entry in ten minutes about the tools that were left out.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.McpApi;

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

    McpApi apiInstance = new McpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    McpServerToolAuthorizeRequest mcpServerToolAuthorizeRequest = new McpServerToolAuthorizeRequest(); // McpServerToolAuthorizeRequest | 
    try {
      McpServerToolAuthorizeResponse result = apiInstance.mcpServerToolAuthorize(orgId, serverId, mcpServerToolAuthorizeRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling McpApi#mcpServerToolAuthorize");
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
| **serverId** | **String**|  | |
| **mcpServerToolAuthorizeRequest** | [**McpServerToolAuthorizeRequest**](McpServerToolAuthorizeRequest.md)|  | |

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

<a id="postServerChallenge"></a>
# **postServerChallenge**
> GetServerChallengeResponse postServerChallenge(orgId, serverId)

Simulated MCP server authorization challenge (POST)

Identical to GET; the HTTP method is only recorded in the audit trail.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.McpApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");
    
    // Configure HTTP bearer authorization: BearerAuth
    HttpBearerAuth BearerAuth = (HttpBearerAuth) defaultClient.getAuthentication("BearerAuth");
    BearerAuth.setBearerToken("BEARER TOKEN");

    McpApi apiInstance = new McpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    try {
      GetServerChallengeResponse result = apiInstance.postServerChallenge(orgId, serverId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling McpApi#postServerChallenge");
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
| **serverId** | **String**|  | |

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

