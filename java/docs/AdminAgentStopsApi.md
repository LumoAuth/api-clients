# AdminAgentStopsApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**adminAgentStopsKillSwitchTestLast**](AdminAgentStopsApi.md#adminAgentStopsKillSwitchTestLast) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Get the result of the last kill switch test |
| [**adminAgentStopsKillSwitchTestRun**](AdminAgentStopsApi.md#adminAgentStopsKillSwitchTestRun) | **POST** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Test the kill switch on a disposable agent |
| [**adminAgentStopsList**](AdminAgentStopsApi.md#adminAgentStopsList) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops | List the stops of agents |
| [**adminAgentStopsReport**](AdminAgentStopsApi.md#adminAgentStopsReport) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/{stopId} | Get the containment report of one stop |
| [**adminAgentStopsRules**](AdminAgentStopsApi.md#adminAgentStopsRules) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/rules | List the automatic stop rules |
| [**adminAgentStopsRulesUpdate**](AdminAgentStopsApi.md#adminAgentStopsRulesUpdate) | **PUT** /orgs/{orgId}/api/v1/admin/agent-stops/rules | Change automatic stop rules |


<a id="adminAgentStopsKillSwitchTestLast"></a>
# **adminAgentStopsKillSwitchTestLast**
> AdminAgentStopsKillSwitchTestLastResponse adminAgentStopsKillSwitchTestLast(orgId)

Get the result of the last kill switch test

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentStopsApi;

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

    AdminAgentStopsApi apiInstance = new AdminAgentStopsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      AdminAgentStopsKillSwitchTestLastResponse result = apiInstance.adminAgentStopsKillSwitchTestLast(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentStopsApi#adminAgentStopsKillSwitchTestLast");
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

<a id="adminAgentStopsKillSwitchTestRun"></a>
# **adminAgentStopsKillSwitchTestRun**
> AdminAgentStopsKillSwitchTestRunResponse adminAgentStopsKillSwitchTestRun(orgId)

Test the kill switch on a disposable agent

Creates a test agent, issues it a token, suspends it, checks that the token and the agent are refused, and deletes it. No real agent is touched. At most one test per organization per minute.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentStopsApi;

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

    AdminAgentStopsApi apiInstance = new AdminAgentStopsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      AdminAgentStopsKillSwitchTestRunResponse result = apiInstance.adminAgentStopsKillSwitchTestRun(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentStopsApi#adminAgentStopsKillSwitchTestRun");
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

<a id="adminAgentStopsList"></a>
# **adminAgentStopsList**
> AdminAgentStopsListResponse adminAgentStopsList(orgId, agentId, limit)

List the stops of agents

Newest first: every use of the kill switch, every automatic stop and every deletion. Kill switch tests are left out unless an agent id of a test agent is given.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentStopsApi;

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

    AdminAgentStopsApi apiInstance = new AdminAgentStopsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String agentId = "agentId_example"; // String | Only the stops of this agent.
    Integer limit = 20; // Integer | 
    try {
      AdminAgentStopsListResponse result = apiInstance.adminAgentStopsList(orgId, agentId, limit);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentStopsApi#adminAgentStopsList");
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
| **agentId** | **String**| Only the stops of this agent. | [optional] |
| **limit** | **Integer**|  | [optional] [default to 20] |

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

<a id="adminAgentStopsReport"></a>
# **adminAgentStopsReport**
> AdminAgentStopsReportResponse adminAgentStopsReport(orgId, stopId)

Get the containment report of one stop

What the stop ended, where it holds already, until when a token that was alive can still be accepted by a resource server that verifies it by itself, what LumoAuth admitted for the agent after the stop (this list should be empty) and what was reported after the stop.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentStopsApi;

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

    AdminAgentStopsApi apiInstance = new AdminAgentStopsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String stopId = "stopId_example"; // String | 
    try {
      AdminAgentStopsReportResponse result = apiInstance.adminAgentStopsReport(orgId, stopId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentStopsApi#adminAgentStopsReport");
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
| **stopId** | **String**|  | |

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

<a id="adminAgentStopsRules"></a>
# **adminAgentStopsRules**
> AdminAgentStopsRulesResponse adminAgentStopsRules(orgId)

List the automatic stop rules

Every rule with its threshold, its response (alert or suspend), the fixed window, the default and the range that the threshold may take.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentStopsApi;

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

    AdminAgentStopsApi apiInstance = new AdminAgentStopsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      AdminAgentStopsRulesResponse result = apiInstance.adminAgentStopsRules(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentStopsApi#adminAgentStopsRules");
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

<a id="adminAgentStopsRulesUpdate"></a>
# **adminAgentStopsRulesUpdate**
> AdminAgentStopsRulesResponse adminAgentStopsRulesUpdate(orgId, adminAgentStopsRulesUpdateRequest)

Change automatic stop rules

Send only the rules to change. A rule that is not named keeps its setting. A threshold outside the rule&#39;s range is refused, and so is an unknown rule or field value. The change is written to the audit log.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminAgentStopsApi;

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

    AdminAgentStopsApi apiInstance = new AdminAgentStopsApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    AdminAgentStopsRulesUpdateRequest adminAgentStopsRulesUpdateRequest = new AdminAgentStopsRulesUpdateRequest(); // AdminAgentStopsRulesUpdateRequest | 
    try {
      AdminAgentStopsRulesResponse result = apiInstance.adminAgentStopsRulesUpdate(orgId, adminAgentStopsRulesUpdateRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminAgentStopsApi#adminAgentStopsRulesUpdate");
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
| **adminAgentStopsRulesUpdateRequest** | [**AdminAgentStopsRulesUpdateRequest**](AdminAgentStopsRulesUpdateRequest.md)|  | |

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

