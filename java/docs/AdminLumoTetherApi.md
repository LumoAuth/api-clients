# AdminLumoTetherApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**adminTetherDevicesApprove**](AdminLumoTetherApi.md#adminTetherDevicesApprove) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/approve | Approve a Lumo Tether device |
| [**adminTetherDevicesGet**](AdminLumoTetherApi.md#adminTetherDevicesGet) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId} | Get a Lumo Tether device |
| [**adminTetherDevicesInventory**](AdminLumoTetherApi.md#adminTetherDevicesInventory) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory | List the inventory files of a Lumo Tether device |
| [**adminTetherDevicesInventoryChanges**](AdminLumoTetherApi.md#adminTetherDevicesInventoryChanges) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory/changes | List the inventory changes of a Lumo Tether device |
| [**adminTetherDevicesList**](AdminLumoTetherApi.md#adminTetherDevicesList) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices | List Lumo Tether devices |
| [**adminTetherDevicesRevoke**](AdminLumoTetherApi.md#adminTetherDevicesRevoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/revoke | Revoke a Lumo Tether device |
| [**adminTetherEventsList**](AdminLumoTetherApi.md#adminTetherEventsList) | **GET** /orgs/{orgId}/api/v1/admin/tether/events | List coding agent events |
| [**adminTetherEventsListContent**](AdminLumoTetherApi.md#adminTetherEventsListContent) | **GET** /orgs/{orgId}/api/v1/admin/tether/events-with-content | List coding agent events with their content |
| [**adminTetherPolicyGet**](AdminLumoTetherApi.md#adminTetherPolicyGet) | **GET** /orgs/{orgId}/api/v1/admin/tether/policy | Get the Lumo Tether collection policy |
| [**adminTetherPolicyUpdate**](AdminLumoTetherApi.md#adminTetherPolicyUpdate) | **PUT** /orgs/{orgId}/api/v1/admin/tether/policy | Update the Lumo Tether collection policy |
| [**adminTetherRulesGet**](AdminLumoTetherApi.md#adminTetherRulesGet) | **GET** /orgs/{orgId}/api/v1/admin/tether/rules | Get the Lumo Tether rules |
| [**adminTetherRulesReplace**](AdminLumoTetherApi.md#adminTetherRulesReplace) | **PUT** /orgs/{orgId}/api/v1/admin/tether/rules | Replace the Lumo Tether rules |
| [**adminTetherSessionsEvents**](AdminLumoTetherApi.md#adminTetherSessionsEvents) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events | List the events of a session |
| [**adminTetherSessionsEventsContent**](AdminLumoTetherApi.md#adminTetherSessionsEventsContent) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events-with-content | List the events of a session with their content |
| [**adminTetherSessionsGet**](AdminLumoTetherApi.md#adminTetherSessionsGet) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id} | Get a coding agent session |
| [**adminTetherSessionsList**](AdminLumoTetherApi.md#adminTetherSessionsList) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions | List coding agent sessions |
| [**adminTetherSettingsGet**](AdminLumoTetherApi.md#adminTetherSettingsGet) | **GET** /orgs/{orgId}/api/v1/admin/tether/settings | Get the Lumo Tether settings |
| [**adminTetherSettingsUpdate**](AdminLumoTetherApi.md#adminTetherSettingsUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/tether/settings | Update the Lumo Tether settings |
| [**adminTetherTokensCreate**](AdminLumoTetherApi.md#adminTetherTokensCreate) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | Create a Lumo Tether enrollment token |
| [**adminTetherTokensDelete**](AdminLumoTetherApi.md#adminTetherTokensDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id} | Delete a Lumo Tether enrollment token |
| [**adminTetherTokensList**](AdminLumoTetherApi.md#adminTetherTokensList) | **GET** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | List Lumo Tether enrollment tokens |
| [**adminTetherTokensRevoke**](AdminLumoTetherApi.md#adminTetherTokensRevoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id}/revoke | Revoke a Lumo Tether enrollment token |


<a id="adminTetherDevicesApprove"></a>
# **adminTetherDevicesApprove**
> AdminPoppyUpdateResponse adminTetherDevicesApprove(orgId, deviceId)

Approve a Lumo Tether device

Accepts a device that waits for approval. It sends its records at its next sync.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String deviceId = "deviceId_example"; // String | 
    try {
      AdminPoppyUpdateResponse result = apiInstance.adminTetherDevicesApprove(orgId, deviceId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherDevicesApprove");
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
| **deviceId** | **String**|  | |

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

<a id="adminTetherDevicesGet"></a>
# **adminTetherDevicesGet**
> AdminPoppyUpdateResponse adminTetherDevicesGet(orgId, deviceId)

Get a Lumo Tether device

One computer: its state, the people on it, and the coding tools that are used there.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String deviceId = "deviceId_example"; // String | 
    try {
      AdminPoppyUpdateResponse result = apiInstance.adminTetherDevicesGet(orgId, deviceId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherDevicesGet");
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
| **deviceId** | **String**|  | |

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

<a id="adminTetherDevicesInventory"></a>
# **adminTetherDevicesInventory**
> AdminTetherDevicesListResponse adminTetherDevicesInventory(orgId, deviceId, page, limit)

List the inventory files of a Lumo Tether device

The instruction, rules, settings, hook, permission and MCP files that the device reported, system-level files first, then by OS account and path. The inventory holds paths, hashes and facts. It never holds the content of a file or the value of a secret: &#x60;secret_vars&#x60; are the names of the variables, headers or options that hold one. A path is &#x60;sha256:&lt;hex&gt;&#x60; when the collection policy hashes paths. Files that the device has not reported within the organization&#39;s retention period are not returned.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String deviceId = "deviceId_example"; // String | 
    Integer page = 1; // Integer | 
    Integer limit = 25; // Integer | 
    try {
      AdminTetherDevicesListResponse result = apiInstance.adminTetherDevicesInventory(orgId, deviceId, page, limit);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherDevicesInventory");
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
| **deviceId** | **String**|  | |
| **page** | **Integer**|  | [optional] [default to 1] |
| **limit** | **Integer**|  | [optional] [default to 25] |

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

<a id="adminTetherDevicesInventoryChanges"></a>
# **adminTetherDevicesInventoryChanges**
> AdminTetherDevicesListResponse adminTetherDevicesInventoryChanges(orgId, deviceId, page, limit)

List the inventory changes of a Lumo Tether device

What differed between two reports of the device, newest first: a new file, a changed file, a removed file, each with its findings (a new hook, a switch to acting without asking, a changed API address, a new or changed MCP server). The first report of a device and OS account is the starting point and lists no change. &#x60;alerting&#x60; says that a finding of the change raises an alert. Changes older than the organization&#39;s retention period are not returned.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String deviceId = "deviceId_example"; // String | 
    Integer page = 1; // Integer | 
    Integer limit = 25; // Integer | 
    try {
      AdminTetherDevicesListResponse result = apiInstance.adminTetherDevicesInventoryChanges(orgId, deviceId, page, limit);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherDevicesInventoryChanges");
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
| **deviceId** | **String**|  | |
| **page** | **Integer**|  | [optional] [default to 1] |
| **limit** | **Integer**|  | [optional] [default to 25] |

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

<a id="adminTetherDevicesList"></a>
# **adminTetherDevicesList**
> AdminTetherDevicesListResponse adminTetherDevicesList(orgId, status, search, page, limit)

List Lumo Tether devices

The computers that are enrolled in Lumo Tether, newest enrollment first.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String status = "all"; // String | 
    String search = "search_example"; // String | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device.
    Integer page = 1; // Integer | 
    Integer limit = 25; // Integer | 
    try {
      AdminTetherDevicesListResponse result = apiInstance.adminTetherDevicesList(orgId, status, search, page, limit);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherDevicesList");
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
| **status** | **String**|  | [optional] [default to all] [enum: all, active, pending, revoked] |
| **search** | **String**| Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. | [optional] |
| **page** | **Integer**|  | [optional] [default to 1] |
| **limit** | **Integer**|  | [optional] [default to 25] |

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

<a id="adminTetherDevicesRevoke"></a>
# **adminTetherDevicesRevoke**
> AdminPoppyUpdateResponse adminTetherDevicesRevoke(orgId, deviceId)

Revoke a Lumo Tether device

Refuses every later request of the device. Another device can then enroll in its place. Its records stay. A device that is already revoked stays as it is.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String deviceId = "deviceId_example"; // String | 
    try {
      AdminPoppyUpdateResponse result = apiInstance.adminTetherDevicesRevoke(orgId, deviceId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherDevicesRevoke");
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
| **deviceId** | **String**|  | |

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

<a id="adminTetherEventsList"></a>
# **adminTetherEventsList**
> AdminTetherSessionsEventsResponse adminTetherEventsList(orgId, person, computer, repo, tool, kind, category, risk, outcome, from, to, cursor, limit)

List coding agent events

Prompts, commands, file changes and tool calls of every device, newest first, without content. Without &#x60;from&#x60;, the last 30 days. Times are UTC. Records older than the organization&#39;s retention period are never returned.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String person = "person_example"; // String | 
    String computer = "computer_example"; // String | 
    String repo = "repo_example"; // String | 
    String tool = "claude-code"; // String | 
    String kind = "session.start"; // String | 
    String category = "sessions"; // String | 
    String risk = "read"; // String | 
    String outcome = "succeeded"; // String | `blocked`: a rule stopped the action. `would_block` and `would_ask`: a rule matched and only recorded the action. `asked`: a rule put the action to a person or to the developer (the event carries `approval`).
    LocalDate from = LocalDate.now(); // LocalDate | 
    LocalDate to = LocalDate.now(); // LocalDate | 
    String cursor = "cursor_example"; // String | `next_cursor` of the previous answer.
    Integer limit = 25; // Integer | 
    try {
      AdminTetherSessionsEventsResponse result = apiInstance.adminTetherEventsList(orgId, person, computer, repo, tool, kind, category, risk, outcome, from, to, cursor, limit);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherEventsList");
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
| **person** | **String**|  | [optional] |
| **computer** | **String**|  | [optional] |
| **repo** | **String**|  | [optional] |
| **tool** | **String**|  | [optional] [enum: claude-code, codex, copilot, cursor, windsurf, devin, kiro] |
| **kind** | **String**|  | [optional] [enum: session.start, session.end, prompt.submit, tool.pre, tool.post, subagent.stop, turn.stop, notice, model.usage] |
| **category** | **String**|  | [optional] [enum: sessions, prompts, shell, shell_output, file_reads, file_edits, mcp, web, skills, subagents, model, other] |
| **risk** | **String**|  | [optional] [enum: read, write, execute, external, destructive, admin] |
| **outcome** | **String**| &#x60;blocked&#x60;: a rule stopped the action. &#x60;would_block&#x60; and &#x60;would_ask&#x60;: a rule matched and only recorded the action. &#x60;asked&#x60;: a rule put the action to a person or to the developer (the event carries &#x60;approval&#x60;). | [optional] [enum: succeeded, failed, denied, blocked, would_block, would_ask, asked] |
| **from** | **LocalDate**|  | [optional] |
| **to** | **LocalDate**|  | [optional] |
| **cursor** | **String**| &#x60;next_cursor&#x60; of the previous answer. | [optional] |
| **limit** | **Integer**|  | [optional] [default to 25] |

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

<a id="adminTetherEventsListContent"></a>
# **adminTetherEventsListContent**
> AdminTetherSessionsEventsResponse adminTetherEventsListContent(orgId, person, computer, repo, tool, kind, category, risk, outcome, from, to, cursor, limit)

List coding agent events with their content

Like the list of events, with the recorded prompts, commands, inputs and outputs, and with the same filters. Needs the permission &#x60;tether.view-content&#x60; and the scope &#x60;admin:tether-content:read&#x60;. Each request is written to the audit log.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String person = "person_example"; // String | 
    String computer = "computer_example"; // String | 
    String repo = "repo_example"; // String | 
    String tool = "claude-code"; // String | 
    String kind = "session.start"; // String | 
    String category = "sessions"; // String | 
    String risk = "read"; // String | 
    String outcome = "succeeded"; // String | As on the list of events.
    LocalDate from = LocalDate.now(); // LocalDate | 
    LocalDate to = LocalDate.now(); // LocalDate | 
    String cursor = "cursor_example"; // String | 
    Integer limit = 25; // Integer | 
    try {
      AdminTetherSessionsEventsResponse result = apiInstance.adminTetherEventsListContent(orgId, person, computer, repo, tool, kind, category, risk, outcome, from, to, cursor, limit);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherEventsListContent");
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
| **person** | **String**|  | [optional] |
| **computer** | **String**|  | [optional] |
| **repo** | **String**|  | [optional] |
| **tool** | **String**|  | [optional] [enum: claude-code, codex, copilot, cursor, windsurf, devin, kiro] |
| **kind** | **String**|  | [optional] [enum: session.start, session.end, prompt.submit, tool.pre, tool.post, subagent.stop, turn.stop, notice, model.usage] |
| **category** | **String**|  | [optional] [enum: sessions, prompts, shell, shell_output, file_reads, file_edits, mcp, web, skills, subagents, model, other] |
| **risk** | **String**|  | [optional] [enum: read, write, execute, external, destructive, admin] |
| **outcome** | **String**| As on the list of events. | [optional] [enum: succeeded, failed, denied, blocked, would_block, would_ask, asked] |
| **from** | **LocalDate**|  | [optional] |
| **to** | **LocalDate**|  | [optional] |
| **cursor** | **String**|  | [optional] |
| **limit** | **Integer**|  | [optional] [default to 25] |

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

<a id="adminTetherPolicyGet"></a>
# **adminTetherPolicyGet**
> AdminPoppyUpdateResponse adminTetherPolicyGet(orgId)

Get the Lumo Tether collection policy

What Lumo Tether records on developers&#39; computers. The rules have their own endpoint; both share one version number.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      AdminPoppyUpdateResponse result = apiInstance.adminTetherPolicyGet(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherPolicyGet");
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

<a id="adminTetherPolicyUpdate"></a>
# **adminTetherPolicyUpdate**
> AdminPoppyUpdateResponse adminTetherPolicyUpdate(orgId, adminTetherPolicyUpdateRequest)

Update the Lumo Tether collection policy

Send the settings that change; a setting that is not sent keeps its value. Devices apply the new version at their next sync. Tell your developers before you record what they type: in some countries the law or a works council requires it.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    AdminTetherPolicyUpdateRequest adminTetherPolicyUpdateRequest = new AdminTetherPolicyUpdateRequest(); // AdminTetherPolicyUpdateRequest | 
    try {
      AdminPoppyUpdateResponse result = apiInstance.adminTetherPolicyUpdate(orgId, adminTetherPolicyUpdateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherPolicyUpdate");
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
| **adminTetherPolicyUpdateRequest** | [**AdminTetherPolicyUpdateRequest**](AdminTetherPolicyUpdateRequest.md)|  | |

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

<a id="adminTetherRulesGet"></a>
# **adminTetherRulesGet**
> AdminPoppyUpdateResponse adminTetherRulesGet(orgId)

Get the Lumo Tether rules

The rules that devices apply before a coding agent runs a tool, in order: the first enabled rule that matches decides.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      AdminPoppyUpdateResponse result = apiInstance.adminTetherRulesGet(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherRulesGet");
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

<a id="adminTetherRulesReplace"></a>
# **adminTetherRulesReplace**
> AdminPoppyUpdateResponse adminTetherRulesReplace(orgId, adminTetherRulesReplaceRequest)

Replace the Lumo Tether rules

Replaces the whole list of rules. A rule that is not in &#x60;list&#x60; is deleted. Keep the &#x60;id&#x60; of a rule to keep its history; a rule without one gets a new ID. A rule that keeps its &#x60;id&#x60; and its &#x60;effect&#x60; also keeps &#x60;severity&#x60;, &#x60;mode&#x60;, &#x60;monitor_until&#x60; and &#x60;approver&#x60; when they are not sent. The settings of the rule set (&#x60;fail&#x60;, &#x60;message&#x60;, &#x60;mode&#x60;, &#x60;monitor_until&#x60;, &#x60;ask_seconds&#x60;) keep their stored value when they are not sent. Devices apply the new version at their next sync. Whether a Deny rule blocks an action also depends on the plan and the device seats: see &#x60;mode&#x60; in the settings.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    AdminTetherRulesReplaceRequest adminTetherRulesReplaceRequest = new AdminTetherRulesReplaceRequest(); // AdminTetherRulesReplaceRequest | 
    try {
      AdminPoppyUpdateResponse result = apiInstance.adminTetherRulesReplace(orgId, adminTetherRulesReplaceRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherRulesReplace");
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
| **adminTetherRulesReplaceRequest** | [**AdminTetherRulesReplaceRequest**](AdminTetherRulesReplaceRequest.md)|  | |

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

<a id="adminTetherSessionsEvents"></a>
# **adminTetherSessionsEvents**
> AdminTetherSessionsEventsResponse adminTetherSessionsEvents(orgId, id, cursor)

List the events of a session

What happened in a session, oldest first, 100 events at a time, without content. &#x60;has_content&#x60; says that content was recorded.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String id = "id_example"; // String | 
    String cursor = "cursor_example"; // String | `next_cursor` of the previous answer.
    try {
      AdminTetherSessionsEventsResponse result = apiInstance.adminTetherSessionsEvents(orgId, id, cursor);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherSessionsEvents");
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
| **id** | **String**|  | |
| **cursor** | **String**| &#x60;next_cursor&#x60; of the previous answer. | [optional] |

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

<a id="adminTetherSessionsEventsContent"></a>
# **adminTetherSessionsEventsContent**
> AdminTetherSessionsEventsResponse adminTetherSessionsEventsContent(orgId, id, cursor)

List the events of a session with their content

Like the events of a session, with the recorded prompts, commands, inputs and outputs. Needs the permission &#x60;tether.view-content&#x60; and the scope &#x60;admin:tether-content:read&#x60;. Each request is written to the audit log.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String id = "id_example"; // String | 
    String cursor = "cursor_example"; // String | `next_cursor` of the previous answer.
    try {
      AdminTetherSessionsEventsResponse result = apiInstance.adminTetherSessionsEventsContent(orgId, id, cursor);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherSessionsEventsContent");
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
| **id** | **String**|  | |
| **cursor** | **String**| &#x60;next_cursor&#x60; of the previous answer. | [optional] |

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

<a id="adminTetherSessionsGet"></a>
# **adminTetherSessionsGet**
> AdminPoppyUpdateResponse adminTetherSessionsGet(orgId, id)

Get a coding agent session

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String id = "id_example"; // String | 
    try {
      AdminPoppyUpdateResponse result = apiInstance.adminTetherSessionsGet(orgId, id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherSessionsGet");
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
| **id** | **String**|  | |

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

<a id="adminTetherSessionsList"></a>
# **adminTetherSessionsList**
> AdminTetherDevicesListResponse adminTetherSessionsList(orgId, person, computer, repo, tool, from, to, page, limit)

List coding agent sessions

The sessions of coding agents, latest activity first. Times are UTC. Records older than the organization&#39;s retention period are never returned.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String person = "person_example"; // String | Part of a name, an email address or an OS account.
    String computer = "computer_example"; // String | Part of a host name, or a device ID.
    String repo = "github.com/acme/app"; // String | 
    String tool = "claude-code"; // String | 
    LocalDate from = LocalDate.now(); // LocalDate | First day.
    LocalDate to = LocalDate.now(); // LocalDate | Last day, included.
    Integer page = 1; // Integer | 
    Integer limit = 25; // Integer | 
    try {
      AdminTetherDevicesListResponse result = apiInstance.adminTetherSessionsList(orgId, person, computer, repo, tool, from, to, page, limit);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherSessionsList");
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
| **person** | **String**| Part of a name, an email address or an OS account. | [optional] |
| **computer** | **String**| Part of a host name, or a device ID. | [optional] |
| **repo** | **String**|  | [optional] |
| **tool** | **String**|  | [optional] [enum: claude-code, codex, copilot, cursor, windsurf, devin, kiro] |
| **from** | **LocalDate**| First day. | [optional] |
| **to** | **LocalDate**| Last day, included. | [optional] |
| **page** | **Integer**|  | [optional] [default to 1] |
| **limit** | **Integer**|  | [optional] [default to 25] |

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

<a id="adminTetherSettingsGet"></a>
# **adminTetherSettingsGet**
> AdminTetherSettingsGetResponse adminTetherSettingsGet(orgId)

Get the Lumo Tether settings

Whether a new device waits for approval, how long records are kept, whether rules deny or only record now, and how many devices may enroll. The mode and the device numbers follow the plan and the device seats; they are read-only here.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      AdminTetherSettingsGetResponse result = apiInstance.adminTetherSettingsGet(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherSettingsGet");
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

<a id="adminTetherSettingsUpdate"></a>
# **adminTetherSettingsUpdate**
> AdminPoppyUpdateResponse adminTetherSettingsUpdate(orgId, adminTetherSettingsUpdateRequest)

Update the Lumo Tether settings

A setting that is not sent keeps its value. A shorter retention period deletes older records the next night; they cannot be restored. Switching approval off does not approve the devices that already wait.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    AdminTetherSettingsUpdateRequest adminTetherSettingsUpdateRequest = new AdminTetherSettingsUpdateRequest(); // AdminTetherSettingsUpdateRequest | 
    try {
      AdminPoppyUpdateResponse result = apiInstance.adminTetherSettingsUpdate(orgId, adminTetherSettingsUpdateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherSettingsUpdate");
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
| **adminTetherSettingsUpdateRequest** | [**AdminTetherSettingsUpdateRequest**](AdminTetherSettingsUpdateRequest.md)|  | |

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

<a id="adminTetherTokensCreate"></a>
# **adminTetherTokensCreate**
> AdminPoppyUpdateResponse adminTetherTokensCreate(orgId, adminTetherTokensCreateRequest)

Create a Lumo Tether enrollment token

A computer enrolls with the token without anyone signing in. The answer holds the token; it cannot be read again.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    AdminTetherTokensCreateRequest adminTetherTokensCreateRequest = new AdminTetherTokensCreateRequest(); // AdminTetherTokensCreateRequest | 
    try {
      AdminPoppyUpdateResponse result = apiInstance.adminTetherTokensCreate(orgId, adminTetherTokensCreateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherTokensCreate");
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
| **adminTetherTokensCreateRequest** | [**AdminTetherTokensCreateRequest**](AdminTetherTokensCreateRequest.md)|  | |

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

<a id="adminTetherTokensDelete"></a>
# **adminTetherTokensDelete**
> MessageResponse adminTetherTokensDelete(orgId, id)

Delete a Lumo Tether enrollment token

Removes a token that was revoked or has expired from the list. A token that can still enroll computers is refused: revoke it first. Computers that the token enrolled stay enrolled.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String id = "id_example"; // String | 
    try {
      MessageResponse result = apiInstance.adminTetherTokensDelete(orgId, id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherTokensDelete");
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
| **id** | **String**|  | |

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

<a id="adminTetherTokensList"></a>
# **adminTetherTokensList**
> AdminTetherDevicesListResponse adminTetherTokensList(orgId, page, limit)

List Lumo Tether enrollment tokens

The enrollment tokens, newest first. The token itself is never returned here, only its first characters.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    Integer page = 1; // Integer | 
    Integer limit = 25; // Integer | 
    try {
      AdminTetherDevicesListResponse result = apiInstance.adminTetherTokensList(orgId, page, limit);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherTokensList");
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
| **page** | **Integer**|  | [optional] [default to 1] |
| **limit** | **Integer**|  | [optional] [default to 25] |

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

<a id="adminTetherTokensRevoke"></a>
# **adminTetherTokensRevoke**
> AdminPoppyUpdateResponse adminTetherTokensRevoke(orgId, id)

Revoke a Lumo Tether enrollment token

No more computers can enroll with the token. Computers that it enrolled stay enrolled.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminLumoTetherApi;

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

    AdminLumoTetherApi apiInstance = new AdminLumoTetherApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String id = "id_example"; // String | 
    try {
      AdminPoppyUpdateResponse result = apiInstance.adminTetherTokensRevoke(orgId, id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminLumoTetherApi#adminTetherTokensRevoke");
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
| **id** | **String**|  | |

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

