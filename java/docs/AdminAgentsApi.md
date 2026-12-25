# AdminAgentsApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**adminAgentLimitsCreate**](AdminAgentsApi.md#adminAgentLimitsCreate) | **POST** /orgs/{orgId}/api/v1/admin/agent-limits | Create a limit rule |
| [**adminAgentLimitsDelete**](AdminAgentsApi.md#adminAgentLimitsDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/agent-limits/{limitId} | Delete a limit rule |
| [**adminAgentLimitsGet**](AdminAgentsApi.md#adminAgentLimitsGet) | **GET** /orgs/{orgId}/api/v1/admin/agent-limits/{limitId} | Get a limit rule |
| [**adminAgentLimitsList**](AdminAgentsApi.md#adminAgentLimitsList) | **GET** /orgs/{orgId}/api/v1/admin/agent-limits | List limit rules |
| [**adminAgentLimitsUpdate**](AdminAgentsApi.md#adminAgentLimitsUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/agent-limits/{limitId} | Change a limit rule |
| [**adminAgentsActivate**](AdminAgentsApi.md#adminAgentsActivate) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/activate | Activate an agent |
| [**adminAgentsAgentsDisable**](AdminAgentsApi.md#adminAgentsAgentsDisable) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/disable | Disable agent |
| [**adminAgentsAgentsEnable**](AdminAgentsApi.md#adminAgentsAgentsEnable) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/enable | Enable agent |
| [**adminAgentsAgentsRotateKey**](AdminAgentsApi.md#adminAgentsAgentsRotateKey) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/rotate-key | Rotate agent API key |
| [**adminAgentsCreate**](AdminAgentsApi.md#adminAgentsCreate) | **POST** /orgs/{orgId}/api/v1/admin/agents | Create a new agent |
| [**adminAgentsDeactivate**](AdminAgentsApi.md#adminAgentsDeactivate) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/deactivate | Deactivate an agent |
| [**adminAgentsDelete**](AdminAgentsApi.md#adminAgentsDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Delete an agent |
| [**adminAgentsGenerateToken**](AdminAgentsApi.md#adminAgentsGenerateToken) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/token | Generate a token for the agent |
| [**adminAgentsGet**](AdminAgentsApi.md#adminAgentsGet) | **GET** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Get a single agent by ID or agentId |
| [**adminAgentsGetScopes**](AdminAgentsApi.md#adminAgentsGetScopes) | **GET** /orgs/{orgId}/api/v1/admin/agents/{agentId}/scopes | Get agent scopes/capabilities |
| [**adminAgentsList**](AdminAgentsApi.md#adminAgentsList) | **GET** /orgs/{orgId}/api/v1/admin/agents | List all agents in the tenant |
| [**adminAgentsReportUsage**](AdminAgentsApi.md#adminAgentsReportUsage) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/usage | Report model tokens and cost for an agent |
| [**adminAgentsRevokeKey**](AdminAgentsApi.md#adminAgentsRevokeKey) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/revoke-key | Revoke agent API key (nullify it so it can no longer authenticate) |
| [**adminAgentsRotateCredentials**](AdminAgentsApi.md#adminAgentsRotateCredentials) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/rotate-credentials | Rotate agent credentials |
| [**adminAgentsSetScopes**](AdminAgentsApi.md#adminAgentsSetScopes) | **PUT** /orgs/{orgId}/api/v1/admin/agents/{agentId}/scopes | Update agent scopes/capabilities |
| [**patchAdminAgentsUpdate**](AdminAgentsApi.md#patchAdminAgentsUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Update an existing agent |
| [**putAdminAgentsUpdate**](AdminAgentsApi.md#putAdminAgentsUpdate) | **PUT** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Update an existing agent |


<a id="adminAgentLimitsCreate"></a>
# **adminAgentLimitsCreate**
> AdminAgentLimitsCreateResponse adminAgentLimitsCreate(orgId, adminAgentLimitsCreateRequest)

Create a limit rule

Creates a rule that limits how often an agent may do an action, how much the amounts may sum up to, or both. The rule applies from the next decision on. Your plan sets how many rules an organization may have.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    AdminAgentLimitsCreateRequest adminAgentLimitsCreateRequest = new AdminAgentLimitsCreateRequest(); // AdminAgentLimitsCreateRequest | 
    try {
      AdminAgentLimitsCreateResponse result = apiInstance.adminAgentLimitsCreate(orgId, adminAgentLimitsCreateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentLimitsCreate");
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
| **adminAgentLimitsCreateRequest** | [**AdminAgentLimitsCreateRequest**](AdminAgentLimitsCreateRequest.md)|  | |

### Return type

[**AdminAgentLimitsCreateResponse**](AdminAgentLimitsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **201** | The rule |  -  |
| **400** | invalid_request: a field is missing or malformed; details.field names it |  -  |
| **403** | plan_limit_reached: the plan allows no further rule |  -  |

<a id="adminAgentLimitsDelete"></a>
# **adminAgentLimitsDelete**
> MessageResponse adminAgentLimitsDelete(orgId, limitId)

Delete a limit rule

Deletes the rule and its counters. The action is no longer limited by it from the next decision on.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String limitId = "limitId_example"; // String | 
    try {
      MessageResponse result = apiInstance.adminAgentLimitsDelete(orgId, limitId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentLimitsDelete");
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
| **limitId** | **String**|  | |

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
| **404** | Limit rule not found |  -  |

<a id="adminAgentLimitsGet"></a>
# **adminAgentLimitsGet**
> AdminAgentLimitsCreateResponse adminAgentLimitsGet(orgId, limitId)

Get a limit rule

One rule, with what it has counted in the window that is running now.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String limitId = "limitId_example"; // String | 
    try {
      AdminAgentLimitsCreateResponse result = apiInstance.adminAgentLimitsGet(orgId, limitId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentLimitsGet");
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
| **limitId** | **String**|  | |

### Return type

[**AdminAgentLimitsCreateResponse**](AdminAgentLimitsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The rule |  -  |
| **404** | Limit rule not found |  -  |

<a id="adminAgentLimitsList"></a>
# **adminAgentLimitsList**
> AdminAgentLimitsListResponse adminAgentLimitsList(orgId, agentId)

List limit rules

Every limit rule of the organization, oldest first, each with what it has counted in the window that is running now. With agent_id, only the rules written for that agent (rules for every agent are not included).

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | Only the rules written for this agent.
    try {
      AdminAgentLimitsListResponse result = apiInstance.adminAgentLimitsList(orgId, agentId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentLimitsList");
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
| **agentId** | **String**| Only the rules written for this agent. | [optional] |

### Return type

[**AdminAgentLimitsListResponse**](AdminAgentLimitsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The rules |  -  |
| **404** | agent_id names no agent of this organization |  -  |

<a id="adminAgentLimitsUpdate"></a>
# **adminAgentLimitsUpdate**
> AdminAgentLimitsCreateResponse adminAgentLimitsUpdate(orgId, limitId, adminAgentLimitsUpdateRequest)

Change a limit rule

Changes the fields that you send; the others keep their value. A change of action, scope, window, currency or agent starts the count of the rule again, because the earlier count was for another rule. Send \&quot;max_amount\&quot;: null or \&quot;max_count\&quot;: null to remove one ceiling; a rule keeps at least one.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String limitId = "limitId_example"; // String | 
    AdminAgentLimitsUpdateRequest adminAgentLimitsUpdateRequest = new AdminAgentLimitsUpdateRequest(); // AdminAgentLimitsUpdateRequest | 
    try {
      AdminAgentLimitsCreateResponse result = apiInstance.adminAgentLimitsUpdate(orgId, limitId, adminAgentLimitsUpdateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentLimitsUpdate");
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
| **limitId** | **String**|  | |
| **adminAgentLimitsUpdateRequest** | [**AdminAgentLimitsUpdateRequest**](AdminAgentLimitsUpdateRequest.md)|  | |

### Return type

[**AdminAgentLimitsCreateResponse**](AdminAgentLimitsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The rule |  -  |
| **400** | invalid_request: a field is malformed; details.field names it |  -  |
| **404** | Limit rule not found |  -  |

<a id="adminAgentsActivate"></a>
# **adminAgentsActivate**
> AdminAgentsActivateResponse adminAgentsActivate(orgId, agentId)

Activate an agent

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    try {
      AdminAgentsActivateResponse result = apiInstance.adminAgentsActivate(orgId, agentId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsActivate");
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
| **agentId** | **String**|  | |

### Return type

[**AdminAgentsActivateResponse**](AdminAgentsActivateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Agent activated. |  -  |
| **400** | The agent holds capabilities that the caller does not hold (switching an agent on needs a caller who could grant all of them), the agent needs a new owner first (its owner was deleted, blocked or switched off: set ownerId with an update), or the agent is revoked. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

<a id="adminAgentsAgentsDisable"></a>
# **adminAgentsAgentsDisable**
> AdminAgentsAgentsDisableResponse adminAgentsAgentsDisable(orgId, agentId)

Disable agent

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    try {
      AdminAgentsAgentsDisableResponse result = apiInstance.adminAgentsAgentsDisable(orgId, agentId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsAgentsDisable");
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
| **agentId** | **String**|  | |

### Return type

[**AdminAgentsAgentsDisableResponse**](AdminAgentsAgentsDisableResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Agent disabled. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

<a id="adminAgentsAgentsEnable"></a>
# **adminAgentsAgentsEnable**
> AdminAgentsAgentsEnableResponse adminAgentsAgentsEnable(orgId, agentId)

Enable agent

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    try {
      AdminAgentsAgentsEnableResponse result = apiInstance.adminAgentsAgentsEnable(orgId, agentId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsAgentsEnable");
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
| **agentId** | **String**|  | |

### Return type

[**AdminAgentsAgentsEnableResponse**](AdminAgentsAgentsEnableResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Agent enabled. |  -  |
| **400** | The agent holds capabilities that the caller does not hold (switching an agent on needs a caller who could grant all of them), the agent needs a new owner first (its owner was deleted, blocked or switched off: set ownerId with an update), or the agent is revoked. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

<a id="adminAgentsAgentsRotateKey"></a>
# **adminAgentsAgentsRotateKey**
> AdminAgentsAgentsRotateKeyResponse adminAgentsAgentsRotateKey(orgId, agentId, adminAgentsAgentsRotateKeyRequest)

Rotate agent API key

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    AdminAgentsAgentsRotateKeyRequest adminAgentsAgentsRotateKeyRequest = new AdminAgentsAgentsRotateKeyRequest(); // AdminAgentsAgentsRotateKeyRequest | Optional lifetime of the new API key. Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days).
    try {
      AdminAgentsAgentsRotateKeyResponse result = apiInstance.adminAgentsAgentsRotateKey(orgId, agentId, adminAgentsAgentsRotateKeyRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsAgentsRotateKey");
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
| **agentId** | **String**|  | |
| **adminAgentsAgentsRotateKeyRequest** | [**AdminAgentsAgentsRotateKeyRequest**](AdminAgentsAgentsRotateKeyRequest.md)| Optional lifetime of the new API key. Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days). | [optional] |

### Return type

[**AdminAgentsAgentsRotateKeyResponse**](AdminAgentsAgentsRotateKeyResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | API key rotated. The new key is returned ONCE and cannot be retrieved again. |  -  |
| **400** | The agent does not authenticate with an API key (identity type other than api_key), or the lifetime is invalid. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

<a id="adminAgentsCreate"></a>
# **adminAgentsCreate**
> AdminAgentsCreateResponse adminAgentsCreate(orgId, adminAgentsCreateRequest)

Create a new agent

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    AdminAgentsCreateRequest adminAgentsCreateRequest = new AdminAgentsCreateRequest(); // AdminAgentsCreateRequest | 
    try {
      AdminAgentsCreateResponse result = apiInstance.adminAgentsCreate(orgId, adminAgentsCreateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsCreate");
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
| **adminAgentsCreateRequest** | [**AdminAgentsCreateRequest**](AdminAgentsCreateRequest.md)|  | |

### Return type

[**AdminAgentsCreateResponse**](AdminAgentsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **201** | Agent created. The generated credential/secret is returned ONCE and cannot be retrieved again. |  -  |
| **400** | Missing required field: name; an invalid budgetPolicy (unknown key, or a value that is not a number greater than zero); or an ownerId that is not an active account of the organization, or one that holds permissions the caller does not hold. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization not found. |  -  |

<a id="adminAgentsDeactivate"></a>
# **adminAgentsDeactivate**
> AdminAgentsDeactivateResponse adminAgentsDeactivate(orgId, agentId)

Deactivate an agent

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    try {
      AdminAgentsDeactivateResponse result = apiInstance.adminAgentsDeactivate(orgId, agentId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsDeactivate");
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
| **agentId** | **String**|  | |

### Return type

[**AdminAgentsDeactivateResponse**](AdminAgentsDeactivateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Agent deactivated. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

<a id="adminAgentsDelete"></a>
# **adminAgentsDelete**
> AdminAgentsDeleteResponse adminAgentsDelete(orgId, agentId)

Delete an agent

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    try {
      AdminAgentsDeleteResponse result = apiInstance.adminAgentsDelete(orgId, agentId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsDelete");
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
| **agentId** | **String**|  | |

### Return type

[**AdminAgentsDeleteResponse**](AdminAgentsDeleteResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Agent deleted. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |
| **409** | The agent belongs to a registered agent platform. Revoke it instead; remove the agent platform to remove its agents. |  -  |

<a id="adminAgentsGenerateToken"></a>
# **adminAgentsGenerateToken**
> AdminAgentsGenerateTokenResponse adminAgentsGenerateToken(orgId, agentId, adminAgentsGenerateTokenRequest)

Generate a token for the agent

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    AdminAgentsGenerateTokenRequest adminAgentsGenerateTokenRequest = new AdminAgentsGenerateTokenRequest(); // AdminAgentsGenerateTokenRequest | 
    try {
      AdminAgentsGenerateTokenResponse result = apiInstance.adminAgentsGenerateToken(orgId, agentId, adminAgentsGenerateTokenRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsGenerateToken");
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
| **agentId** | **String**|  | |
| **adminAgentsGenerateTokenRequest** | [**AdminAgentsGenerateTokenRequest**](AdminAgentsGenerateTokenRequest.md)|  | [optional] |

### Return type

[**AdminAgentsGenerateTokenResponse**](AdminAgentsGenerateTokenResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | A generated agent token. The token value is returned ONCE. |  -  |
| **400** | Inactive agent, an agent or MCP server that only takes DPoP-bound tokens when no &#x60;dpopJkt&#x60; was sent (the message names the field), a &#x60;dpopJkt&#x60; that is not a SHA-256 JWK thumbprint, requested scopes outside the agent&#39;s capabilities, a resource that is not an active MCP server of this organization, or expiresIn above 3600 without a resource. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |
| **429** | budget_exceeded: the agent budget is spent. A token mint counts as one call. Retry-After holds the seconds until the spent window starts again. |  -  |

<a id="adminAgentsGet"></a>
# **adminAgentsGet**
> AdminAgentsGetResponse adminAgentsGet(orgId, agentId)

Get a single agent by ID or agentId

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    try {
      AdminAgentsGetResponse result = apiInstance.adminAgentsGet(orgId, agentId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsGet");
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
| **agentId** | **String**|  | |

### Return type

[**AdminAgentsGetResponse**](AdminAgentsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The agent record. &#x60;ownerId&#x60; / &#x60;owner&#x60; name the agent&#39;s owner: the account that created it (for an agent created with an API key, the key&#39;s creator), or the one that &#x60;ownerId&#x60; named since; null for an agent without an owner. Just-in-time access is asked in the owner&#39;s name, and the owner cannot review the agent&#39;s JIT requests. &#x60;createdBy&#x60; is the same account. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

<a id="adminAgentsGetScopes"></a>
# **adminAgentsGetScopes**
> AdminAgentsGetScopesResponse adminAgentsGetScopes(orgId, agentId)

Get agent scopes/capabilities

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    try {
      AdminAgentsGetScopesResponse result = apiInstance.adminAgentsGetScopes(orgId, agentId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsGetScopes");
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
| **agentId** | **String**|  | |

### Return type

[**AdminAgentsGetScopesResponse**](AdminAgentsGetScopesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Agent scopes/capabilities. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

<a id="adminAgentsList"></a>
# **adminAgentsList**
> AdminAgentsListResponse adminAgentsList(orgId, sortBy, sortDir)

List all agents in the tenant

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String sortBy = "name"; // String | Sort field. Default: name. Another value is ignored.
    String sortDir = "ASC"; // String | Sort direction, used with sortBy.
    try {
      AdminAgentsListResponse result = apiInstance.adminAgentsList(orgId, sortBy, sortDir);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsList");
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
| **sortBy** | **String**| Sort field. Default: name. Another value is ignored. | [optional] [enum: name, agentId, status, createdAt, lastUsedAt] |
| **sortDir** | **String**| Sort direction, used with sortBy. | [optional] [default to ASC] [enum: ASC, DESC] |

### Return type

[**AdminAgentsListResponse**](AdminAgentsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Paginated list of agents. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization not found. |  -  |

<a id="adminAgentsReportUsage"></a>
# **adminAgentsReportUsage**
> AdminAgentsReportUsageResponse adminAgentsReportUsage(orgId, agentId, adminAgentsReportUsageRequest)

Report model tokens and cost for an agent

For a trusted component of your organization, such as an AI gateway&#39;s spend callback or an orchestrator, that sees the agent&#39;s model calls. Adds the tokens and cost to the agent&#39;s budget windows (current UTC hour, day and month), exactly like POST /agents/me/usage from the agent itself. The report adds no API call and is accepted even when the budget is spent.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    AdminAgentsReportUsageRequest adminAgentsReportUsageRequest = new AdminAgentsReportUsageRequest(); // AdminAgentsReportUsageRequest | 
    try {
      AdminAgentsReportUsageResponse result = apiInstance.adminAgentsReportUsage(orgId, agentId, adminAgentsReportUsageRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsReportUsage");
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
| **agentId** | **String**|  | |
| **adminAgentsReportUsageRequest** | [**AdminAgentsReportUsageRequest**](AdminAgentsReportUsageRequest.md)|  | |

### Return type

[**AdminAgentsReportUsageResponse**](AdminAgentsReportUsageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Recorded. |  -  |
| **400** | tokens or cost_usd is missing, negative, too large or not a number. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

<a id="adminAgentsRevokeKey"></a>
# **adminAgentsRevokeKey**
> AdminAgentsRevokeKeyResponse adminAgentsRevokeKey(orgId, agentId)

Revoke agent API key (nullify it so it can no longer authenticate)

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    try {
      AdminAgentsRevokeKeyResponse result = apiInstance.adminAgentsRevokeKey(orgId, agentId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsRevokeKey");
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
| **agentId** | **String**|  | |

### Return type

[**AdminAgentsRevokeKeyResponse**](AdminAgentsRevokeKeyResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Agent API key revoked (nullified). |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

<a id="adminAgentsRotateCredentials"></a>
# **adminAgentsRotateCredentials**
> AdminAgentsRotateCredentialsResponse adminAgentsRotateCredentials(orgId, agentId, adminAgentsAgentsRotateKeyRequest)

Rotate agent credentials

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    AdminAgentsAgentsRotateKeyRequest adminAgentsAgentsRotateKeyRequest = new AdminAgentsAgentsRotateKeyRequest(); // AdminAgentsAgentsRotateKeyRequest | For an api_key agent, the optional lifetime of the new key (ignored for a client secret). Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days).
    try {
      AdminAgentsRotateCredentialsResponse result = apiInstance.adminAgentsRotateCredentials(orgId, agentId, adminAgentsAgentsRotateKeyRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsRotateCredentials");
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
| **agentId** | **String**|  | |
| **adminAgentsAgentsRotateKeyRequest** | [**AdminAgentsAgentsRotateKeyRequest**](AdminAgentsAgentsRotateKeyRequest.md)| For an api_key agent, the optional lifetime of the new key (ignored for a client secret). Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days). | [optional] |

### Return type

[**AdminAgentsRotateCredentialsResponse**](AdminAgentsRotateCredentialsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Credentials rotated. The new secret is returned ONCE and cannot be retrieved again. |  -  |
| **400** | Credentials cannot be rotated for this agent (invalid identity type). |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

<a id="adminAgentsSetScopes"></a>
# **adminAgentsSetScopes**
> AdminAgentsSetScopesResponse adminAgentsSetScopes(orgId, agentId, adminAgentsSetScopesRequest)

Update agent scopes/capabilities

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    AdminAgentsSetScopesRequest adminAgentsSetScopesRequest = new AdminAgentsSetScopesRequest(); // AdminAgentsSetScopesRequest | 
    try {
      AdminAgentsSetScopesResponse result = apiInstance.adminAgentsSetScopes(orgId, agentId, adminAgentsSetScopesRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#adminAgentsSetScopes");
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
| **agentId** | **String**|  | |
| **adminAgentsSetScopesRequest** | [**AdminAgentsSetScopesRequest**](AdminAgentsSetScopesRequest.md)|  | |

### Return type

[**AdminAgentsSetScopesResponse**](AdminAgentsSetScopesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Agent scopes updated. |  -  |
| **400** | scopes array is required. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

<a id="patchAdminAgentsUpdate"></a>
# **patchAdminAgentsUpdate**
> PutAdminAgentsUpdateResponse patchAdminAgentsUpdate(orgId, agentId, putAdminAgentsUpdateRequest)

Update an existing agent

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    PutAdminAgentsUpdateRequest putAdminAgentsUpdateRequest = new PutAdminAgentsUpdateRequest(); // PutAdminAgentsUpdateRequest | 
    try {
      PutAdminAgentsUpdateResponse result = apiInstance.patchAdminAgentsUpdate(orgId, agentId, putAdminAgentsUpdateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#patchAdminAgentsUpdate");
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
| **agentId** | **String**|  | |
| **putAdminAgentsUpdateRequest** | [**PutAdminAgentsUpdateRequest**](PutAdminAgentsUpdateRequest.md)|  | |

### Return type

[**PutAdminAgentsUpdateResponse**](PutAdminAgentsUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Agent updated. |  -  |
| **400** | Invalid budgetPolicy (an unknown key, or a value that is not a number greater than zero); canActOnBehalfOfUsers that is not true or false; when switching delegation on, an editor who does not hold every capability of the agent; an ownerId that is not an active account of the organization, or one that holds permissions the caller does not hold; or status active for an agent that needs a new owner. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

<a id="putAdminAgentsUpdate"></a>
# **putAdminAgentsUpdate**
> PutAdminAgentsUpdateResponse putAdminAgentsUpdate(orgId, agentId, putAdminAgentsUpdateRequest)

Update an existing agent

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentsApi;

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

    AdminAgentsApi apiInstance = new AdminAgentsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | 
    PutAdminAgentsUpdateRequest putAdminAgentsUpdateRequest = new PutAdminAgentsUpdateRequest(); // PutAdminAgentsUpdateRequest | 
    try {
      PutAdminAgentsUpdateResponse result = apiInstance.putAdminAgentsUpdate(orgId, agentId, putAdminAgentsUpdateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentsApi#putAdminAgentsUpdate");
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
| **agentId** | **String**|  | |
| **putAdminAgentsUpdateRequest** | [**PutAdminAgentsUpdateRequest**](PutAdminAgentsUpdateRequest.md)|  | |

### Return type

[**PutAdminAgentsUpdateResponse**](PutAdminAgentsUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Agent updated. |  -  |
| **400** | Invalid budgetPolicy (an unknown key, or a value that is not a number greater than zero); canActOnBehalfOfUsers that is not true or false; when switching delegation on, an editor who does not hold every capability of the agent; an ownerId that is not an active account of the organization, or one that holds permissions the caller does not hold; or status active for an agent that needs a new owner. |  -  |
| **401** | Authentication required. |  -  |
| **403** | Admin privileges required. |  -  |
| **404** | Organization or agent not found. |  -  |

