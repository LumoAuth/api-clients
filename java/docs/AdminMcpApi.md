# AdminMcpApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**adminMcpLocalServersReady**](AdminMcpApi.md#adminMcpLocalServersReady) | **POST** /orgs/{orgId}/api/v1/admin/mcp/local-servers | Register an MCP server on localhost, or get a new key for it |
| [**adminMcpServersCreate**](AdminMcpApi.md#adminMcpServersCreate) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers | Register an MCP server |
| [**adminMcpServersDelete**](AdminMcpApi.md#adminMcpServersDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Delete an MCP server |
| [**adminMcpServersGet**](AdminMcpApi.md#adminMcpServersGet) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Get an MCP server |
| [**adminMcpServersGrantsList**](AdminMcpApi.md#adminMcpServersGrantsList) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants | List the agents allowed to call tools of an MCP server |
| [**adminMcpServersGrantsRemove**](AdminMcpApi.md#adminMcpServersGrantsRemove) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/{agentId} | Remove every grant of an agent on an MCP server |
| [**adminMcpServersGrantsSet**](AdminMcpApi.md#adminMcpServersGrantsSet) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/{agentId} | Set the tools of an MCP server that an agent may call |
| [**adminMcpServersList**](AdminMcpApi.md#adminMcpServersList) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers | List MCP servers |
| [**adminMcpServersServerKeyCreate**](AdminMcpApi.md#adminMcpServersServerKeyCreate) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/server-key | Create or replace the server key of an MCP server |
| [**adminMcpServersServerKeyRevoke**](AdminMcpApi.md#adminMcpServersServerKeyRevoke) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/server-key | Remove every server key of an MCP server |
| [**adminMcpServersToolsApprove**](AdminMcpApi.md#adminMcpServersToolsApprove) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools/approve | Approve tool definitions of an MCP server |
| [**adminMcpServersToolsKind**](AdminMcpApi.md#adminMcpServersToolsKind) | **POST** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools/kind | Set the kind of a tool of an MCP server |
| [**adminMcpServersToolsList**](AdminMcpApi.md#adminMcpServersToolsList) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools | List the tools of an MCP server (tool inventory) |
| [**adminMcpServersUserGrantsList**](AdminMcpApi.md#adminMcpServersUserGrantsList) | **GET** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users | List the people allowed to call tools of an MCP server |
| [**adminMcpServersUserGrantsRemove**](AdminMcpApi.md#adminMcpServersUserGrantsRemove) | **DELETE** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users/{userId} | Remove every grant of a user on an MCP server |
| [**adminMcpServersUserGrantsSet**](AdminMcpApi.md#adminMcpServersUserGrantsSet) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users/{userId} | Set the tools of an MCP server that a user may call |
| [**patchAdminMcpServersUpdate**](AdminMcpApi.md#patchAdminMcpServersUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Update an MCP server |
| [**putAdminMcpServersUpdate**](AdminMcpApi.md#putAdminMcpServersUpdate) | **PUT** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Update an MCP server (same as PATCH: only the fields that are sent change) |


<a id="adminMcpLocalServersReady"></a>
# **adminMcpLocalServersReady**
> AdminMcpLocalServersReadyResponse adminMcpLocalServersReady(orgId, adminMcpLocalServersReadyRequest)

Register an MCP server on localhost, or get a new key for it

Registers an MCP server whose Resource URI is a loopback address in local development mode, and returns its server key once. When the address is registered already and the server is in local development mode, the call changes no setting and returns a new key; the earlier key stays valid for 24 hours. &#x60;npx lumoauth dev&#x60; uses this call. A public address is registered with POST /admin/mcp/servers.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    AdminMcpLocalServersReadyRequest adminMcpLocalServersReadyRequest = new AdminMcpLocalServersReadyRequest(); // AdminMcpLocalServersReadyRequest | 
    try {
      AdminMcpLocalServersReadyResponse result = apiInstance.adminMcpLocalServersReady(orgId, adminMcpLocalServersReadyRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpLocalServersReady");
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
| **adminMcpLocalServersReadyRequest** | [**AdminMcpLocalServersReadyRequest**](AdminMcpLocalServersReadyRequest.md)|  | |

### Return type

[**AdminMcpLocalServersReadyResponse**](AdminMcpLocalServersReadyResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The server existed; new key |  -  |
| **201** | Server registered |  -  |
| **400** | resource_uri is not a loopback address, or an unknown preset |  -  |
| **409** | The address belongs to a server that is not in local development mode |  -  |

<a id="adminMcpServersCreate"></a>
# **adminMcpServersCreate**
> AdminMcpServersCreateResponse adminMcpServersCreate(orgId, mcpServerWrite)

Register an MCP server

The &#x60;resource_uri&#x60; is stored and returned in canonical form: lower-case scheme and host, no default port, no trailing slash, no dot segments. Token requests match it in any equivalent spelling.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    McpServerWrite mcpServerWrite = new McpServerWrite(); // McpServerWrite | 
    try {
      AdminMcpServersCreateResponse result = apiInstance.adminMcpServersCreate(orgId, mcpServerWrite);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersCreate");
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
| **mcpServerWrite** | [**McpServerWrite**](McpServerWrite.md)|  | |

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **201** | MCP server created |  -  |
| **400** | Invalid resource_uri, or a field that cannot be set (include_scope_in_challenge, bearer_methods_supported) |  -  |
| **409** | An MCP server with this resource_uri already exists |  -  |
| **422** | validation_error |  -  |

<a id="adminMcpServersDelete"></a>
# **adminMcpServersDelete**
> MessageResponse adminMcpServersDelete(orgId, serverId)

Delete an MCP server

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    try {
      MessageResponse result = apiInstance.adminMcpServersDelete(orgId, serverId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersDelete");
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

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | MCP server deleted |  -  |
| **404** | MCP server not found |  -  |

<a id="adminMcpServersGet"></a>
# **adminMcpServersGet**
> AdminMcpServersGetResponse adminMcpServersGet(orgId, serverId)

Get an MCP server

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    try {
      AdminMcpServersGetResponse result = apiInstance.adminMcpServersGet(orgId, serverId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersGet");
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

[**AdminMcpServersGetResponse**](AdminMcpServersGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | MCP server |  -  |
| **404** | MCP server not found |  -  |

<a id="adminMcpServersGrantsList"></a>
# **adminMcpServersGrantsList**
> AdminMcpServersGrantsListResponse adminMcpServersGrantsList(orgId, serverId, agentId)

List the agents allowed to call tools of an MCP server

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    String agentId = "agentId_example"; // String | Only the grants of this agent (agentId or numeric id).
    try {
      AdminMcpServersGrantsListResponse result = apiInstance.adminMcpServersGrantsList(orgId, serverId, agentId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersGrantsList");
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
| **agentId** | **String**| Only the grants of this agent (agentId or numeric id). | [optional] |

### Return type

[**AdminMcpServersGrantsListResponse**](AdminMcpServersGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | One entry per agent that holds a grant on the server. |  -  |
| **404** | MCP server or agent not found |  -  |

<a id="adminMcpServersGrantsRemove"></a>
# **adminMcpServersGrantsRemove**
> AdminMcpServersGrantsRemoveResponse adminMcpServersGrantsRemove(orgId, serverId, agentId)

Remove every grant of an agent on an MCP server

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    try {
      AdminMcpServersGrantsRemoveResponse result = apiInstance.adminMcpServersGrantsRemove(orgId, serverId, agentId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersGrantsRemove");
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
| **agentId** | **String**|  | |

### Return type

[**AdminMcpServersGrantsRemoveResponse**](AdminMcpServersGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The agent may no longer call tools of the server. |  -  |
| **404** | MCP server or agent not found |  -  |

<a id="adminMcpServersGrantsSet"></a>
# **adminMcpServersGrantsSet**
> AdminMcpServersGrantsSetResponse adminMcpServersGrantsSet(orgId, serverId, agentId, adminMcpServersGrantsSetRequest)

Set the tools of an MCP server that an agent may call

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    AdminMcpServersGrantsSetRequest adminMcpServersGrantsSetRequest = new AdminMcpServersGrantsSetRequest(); // AdminMcpServersGrantsSetRequest | 
    try {
      AdminMcpServersGrantsSetResponse result = apiInstance.adminMcpServersGrantsSet(orgId, serverId, agentId, adminMcpServersGrantsSetRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersGrantsSet");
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
| **agentId** | **String**|  | |
| **adminMcpServersGrantsSetRequest** | [**AdminMcpServersGrantsSetRequest**](AdminMcpServersGrantsSetRequest.md)|  | |

### Return type

[**AdminMcpServersGrantsSetResponse**](AdminMcpServersGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The agent&#39;s grants on the server after the change. |  -  |
| **400** | Neither tools nor all_tools sent, tools is not a list of names, a name contains / : # or *, is empty or too long, or more than 200 names |  -  |
| **404** | MCP server or agent not found |  -  |

<a id="adminMcpServersList"></a>
# **adminMcpServersList**
> AdminMcpServersListResponse adminMcpServersList(orgId, page, limit, search)

List MCP servers

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    Integer page = 1; // Integer | Page number.
    Integer limit = 25; // Integer | MCP servers per page (1 to 100).
    String search = "search_example"; // String | MCP servers whose name, server ID or resource URI contains this text (case-sensitive).
    try {
      AdminMcpServersListResponse result = apiInstance.adminMcpServersList(orgId, page, limit, search);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersList");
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
| **page** | **Integer**| Page number. | [optional] [default to 1] |
| **limit** | **Integer**| MCP servers per page (1 to 100). | [optional] [default to 25] |
| **search** | **String**| MCP servers whose name, server ID or resource URI contains this text (case-sensitive). | [optional] |

### Return type

[**AdminMcpServersListResponse**](AdminMcpServersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | MCP servers |  -  |

<a id="adminMcpServersServerKeyCreate"></a>
# **adminMcpServersServerKeyCreate**
> AdminMcpServersServerKeyCreateResponse adminMcpServersServerKeyCreate(orgId, serverId, adminMcpServersServerKeyCreateRequest)

Create or replace the server key of an MCP server

The server key is the credential with which the MCP server asks LumoAuth as itself: for the stop check before a tool runs, for per-tool decisions and to report its tools. Without a body LumoAuth creates an Ed25519 key pair, returns the private half once (&#x60;server_key&#x60;, for the environment value LUMOAUTH_MCP_SERVER_KEY) and stores only the public half. With &#x60;public_key&#x60; it registers a key pair that you created yourself. A key that this call replaces stays valid for 24 hours, so you can deploy the new one without a gap.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    AdminMcpServersServerKeyCreateRequest adminMcpServersServerKeyCreateRequest = new AdminMcpServersServerKeyCreateRequest(); // AdminMcpServersServerKeyCreateRequest | 
    try {
      AdminMcpServersServerKeyCreateResponse result = apiInstance.adminMcpServersServerKeyCreate(orgId, serverId, adminMcpServersServerKeyCreateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersServerKeyCreate");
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
| **adminMcpServersServerKeyCreateRequest** | [**AdminMcpServersServerKeyCreateRequest**](AdminMcpServersServerKeyCreateRequest.md)|  | [optional] |

### Return type

[**AdminMcpServersServerKeyCreateResponse**](AdminMcpServersServerKeyCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **201** | The key. &#x60;server_key&#x60; is returned only here. |  -  |
| **400** | public_key is not an Ed25519 public key, or the server checks no token |  -  |
| **401** | insufficient_user_authentication: the access token needs a recent sign-in |  -  |
| **404** | MCP server not found |  -  |

<a id="adminMcpServersServerKeyRevoke"></a>
# **adminMcpServersServerKeyRevoke**
> MessageResponse adminMcpServersServerKeyRevoke(orgId, serverId)

Remove every server key of an MCP server

After this the MCP server can no longer ask LumoAuth as itself. A server that still runs with the removed key then refuses tool calls until a new key is deployed.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    try {
      MessageResponse result = apiInstance.adminMcpServersServerKeyRevoke(orgId, serverId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersServerKeyRevoke");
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
| **404** | MCP server not found |  -  |

<a id="adminMcpServersToolsApprove"></a>
# **adminMcpServersToolsApprove**
> AdminMcpServersToolsApproveResponse adminMcpServersToolsApprove(orgId, serverId, adminMcpServersToolsApproveRequest)

Approve tool definitions of an MCP server

Makes a waiting definition the approved one (the pin). Name each tool with the hash that you reviewed (&#x60;waiting_hash&#x60; from the tool list): if the server reported another definition in the meantime the call answers 409 and approves nothing. To approve everything that waits, send &#x60;\&quot;all\&quot;: true&#x60; with &#x60;waiting_version&#x60; from the tool list that you reviewed: if anything was added to, changed in or taken out of the waiting list since then, the call answers 409 and approves nothing. A 409 carries &#x60;waiting_version&#x60; and &#x60;waiting&#x60; (name and hash of each waiting definition) as they are now.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    AdminMcpServersToolsApproveRequest adminMcpServersToolsApproveRequest = new AdminMcpServersToolsApproveRequest(); // AdminMcpServersToolsApproveRequest | 
    try {
      AdminMcpServersToolsApproveResponse result = apiInstance.adminMcpServersToolsApprove(orgId, serverId, adminMcpServersToolsApproveRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersToolsApprove");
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
| **adminMcpServersToolsApproveRequest** | [**AdminMcpServersToolsApproveRequest**](AdminMcpServersToolsApproveRequest.md)|  | |

### Return type

[**AdminMcpServersToolsApproveResponse**](AdminMcpServersToolsApproveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Approved. |  -  |
| **400** | Neither tools nor all, all without waiting_version, or a malformed entry |  -  |
| **404** | MCP server not found |  -  |
| **409** | A named tool is unknown (&#x60;reason: unknown_tool&#x60;), its name can never be granted (&#x60;not_grantable&#x60;), its waiting definition has another hash now (&#x60;definition_changed&#x60;), or the waiting list is not the reviewed one (&#x60;inventory_changed&#x60;). Nothing was approved. The answer carries &#x60;waiting_version&#x60; and &#x60;waiting&#x60; as they are now. |  -  |

<a id="adminMcpServersToolsKind"></a>
# **adminMcpServersToolsKind**
> MessageResponse adminMcpServersToolsKind(orgId, serverId, adminMcpServersToolsKindRequest)

Set the kind of a tool of an MCP server

The kind (&#x60;read&#x60;, &#x60;write&#x60;, &#x60;execute&#x60;, &#x60;external&#x60;, &#x60;destructive&#x60; or &#x60;admin&#x60;) decides which rule of the per-tool grants applies to the tool. By default it is the kind that the name and the annotations of the tool suggested when its definition was approved. &#x60;kind: null&#x60; returns to that default. The list of tools shows the kind that they suggest now as &#x60;suggested_kind&#x60;.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    AdminMcpServersToolsKindRequest adminMcpServersToolsKindRequest = new AdminMcpServersToolsKindRequest(); // AdminMcpServersToolsKindRequest | 
    try {
      MessageResponse result = apiInstance.adminMcpServersToolsKind(orgId, serverId, adminMcpServersToolsKindRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersToolsKind");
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
| **adminMcpServersToolsKindRequest** | [**AdminMcpServersToolsKindRequest**](AdminMcpServersToolsKindRequest.md)|  | |

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Set |  -  |
| **400** | Unknown kind |  -  |
| **404** | MCP server or tool not found |  -  |

<a id="adminMcpServersToolsList"></a>
# **adminMcpServersToolsList**
> AdminMcpServersToolsListResponse adminMcpServersToolsList(orgId, serverId, include, state)

List the tools of an MCP server (tool inventory)

The tools that the MCP server reported, each with its state: &#x60;approved&#x60;, &#x60;new&#x60; (never approved) or &#x60;changed&#x60; (a definition that differs from the approved one waits). A tool whose name cannot be granted (&#x60;grantable: false&#x60;) stays &#x60;new&#x60;, has no &#x60;waiting_hash&#x60; and cannot be approved. &#x60;include&#x3D;definitions&#x60; adds the approved and the waiting definition of each tool.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    String include = "definitions"; // String | 
    String state = "approved"; // String | Only tools in this state. `waiting` = new or changed.
    try {
      AdminMcpServersToolsListResponse result = apiInstance.adminMcpServersToolsList(orgId, serverId, include, state);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersToolsList");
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
| **include** | **String**|  | [optional] [enum: definitions] |
| **state** | **String**| Only tools in this state. &#x60;waiting&#x60; &#x3D; new or changed. | [optional] [enum: approved, new, changed, waiting] |

### Return type

[**AdminMcpServersToolsListResponse**](AdminMcpServersToolsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The inventory. |  -  |
| **404** | MCP server not found |  -  |

<a id="adminMcpServersUserGrantsList"></a>
# **adminMcpServersUserGrantsList**
> AdminMcpServersUserGrantsListResponse adminMcpServersUserGrantsList(orgId, serverId)

List the people allowed to call tools of an MCP server

One entry per user with a grant of their own. People who are allowed through a group relation are not listed.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    try {
      AdminMcpServersUserGrantsListResponse result = apiInstance.adminMcpServersUserGrantsList(orgId, serverId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersUserGrantsList");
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

[**AdminMcpServersUserGrantsListResponse**](AdminMcpServersUserGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | One entry per user that holds a grant on the server. |  -  |
| **404** | MCP server not found |  -  |

<a id="adminMcpServersUserGrantsRemove"></a>
# **adminMcpServersUserGrantsRemove**
> AdminMcpServersUserGrantsRemoveResponse adminMcpServersUserGrantsRemove(orgId, serverId, userId)

Remove every grant of a user on an MCP server

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    String userId = "userId_example"; // String | 
    try {
      AdminMcpServersUserGrantsRemoveResponse result = apiInstance.adminMcpServersUserGrantsRemove(orgId, serverId, userId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersUserGrantsRemove");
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
| **userId** | **String**|  | |

### Return type

[**AdminMcpServersUserGrantsRemoveResponse**](AdminMcpServersUserGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The user holds no grant of their own on the server. The same shape as after PUT. |  -  |
| **404** | MCP server or user not found |  -  |

<a id="adminMcpServersUserGrantsSet"></a>
# **adminMcpServersUserGrantsSet**
> AdminMcpServersUserGrantsSetResponse adminMcpServersUserGrantsSet(orgId, serverId, userId, adminMcpServersGrantsSetRequest)

Set the tools of an MCP server that a user may call

Needs &#x60;agents.edit&#x60; and &#x60;zanzibar.create&#x60;; taking a grant away with it also needs &#x60;zanzibar.delete&#x60;.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    String userId = "userId_example"; // String | 
    AdminMcpServersGrantsSetRequest adminMcpServersGrantsSetRequest = new AdminMcpServersGrantsSetRequest(); // AdminMcpServersGrantsSetRequest | 
    try {
      AdminMcpServersUserGrantsSetResponse result = apiInstance.adminMcpServersUserGrantsSet(orgId, serverId, userId, adminMcpServersGrantsSetRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#adminMcpServersUserGrantsSet");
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
| **userId** | **String**|  | |
| **adminMcpServersGrantsSetRequest** | [**AdminMcpServersGrantsSetRequest**](AdminMcpServersGrantsSetRequest.md)|  | |

### Return type

[**AdminMcpServersUserGrantsSetResponse**](AdminMcpServersUserGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The user&#39;s grants on the server after the change. |  -  |
| **400** | Neither tools nor all_tools sent, tools is not a list of names, a name contains / : # or *, is empty or too long, or more than 200 names |  -  |
| **404** | MCP server or user not found |  -  |

<a id="patchAdminMcpServersUpdate"></a>
# **patchAdminMcpServersUpdate**
> AdminMcpServersCreateResponse patchAdminMcpServersUpdate(orgId, serverId, mcpServerWrite)

Update an MCP server

Only the fields that are sent change; each is judged as on create. &#x60;resource_uri&#x60; cannot be changed (400): register a new server for another address. Changes apply to the next token request.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    McpServerWrite mcpServerWrite = new McpServerWrite(); // McpServerWrite | 
    try {
      AdminMcpServersCreateResponse result = apiInstance.patchAdminMcpServersUpdate(orgId, serverId, mcpServerWrite);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#patchAdminMcpServersUpdate");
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
| **mcpServerWrite** | [**McpServerWrite**](McpServerWrite.md)|  | |

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated MCP server |  -  |
| **400** | resource_uri changed, a switch that is not a JSON boolean, or a field that cannot be set (include_scope_in_challenge, bearer_methods_supported) |  -  |
| **404** | MCP server not found |  -  |
| **422** | validation_error |  -  |

<a id="putAdminMcpServersUpdate"></a>
# **putAdminMcpServersUpdate**
> AdminMcpServersCreateResponse putAdminMcpServersUpdate(orgId, serverId, mcpServerWrite)

Update an MCP server (same as PATCH: only the fields that are sent change)

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminMcpApi;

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

    AdminMcpApi apiInstance = new AdminMcpApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String serverId = "serverId_example"; // String | 
    McpServerWrite mcpServerWrite = new McpServerWrite(); // McpServerWrite | 
    try {
      AdminMcpServersCreateResponse result = apiInstance.putAdminMcpServersUpdate(orgId, serverId, mcpServerWrite);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminMcpApi#putAdminMcpServersUpdate");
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
| **mcpServerWrite** | [**McpServerWrite**](McpServerWrite.md)|  | |

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Updated MCP server |  -  |
| **400** | resource_uri changed, or a field that cannot be set |  -  |
| **404** | MCP server not found |  -  |
| **422** | validation_error |  -  |

