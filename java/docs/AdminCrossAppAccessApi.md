# AdminCrossAppAccessApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**adminCrossAppAccessClientGet**](AdminCrossAppAccessApi.md#adminCrossAppAccessClientGet) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Get the Cross App Access flags of an OAuth client |
| [**adminCrossAppAccessClientUpdate**](AdminCrossAppAccessApi.md#adminCrossAppAccessClientUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Set the Cross App Access flags of an OAuth client (only the fields that are sent change) |
| [**adminCrossAppAccessIssuersCreate**](AdminCrossAppAccessApi.md#adminCrossAppAccessIssuersCreate) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | Register a trusted issuer of Cross App Access |
| [**adminCrossAppAccessIssuersDelete**](AdminCrossAppAccessApi.md#adminCrossAppAccessIssuersDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Remove a trusted issuer of Cross App Access |
| [**adminCrossAppAccessIssuersGet**](AdminCrossAppAccessApi.md#adminCrossAppAccessIssuersGet) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Get a trusted issuer of Cross App Access |
| [**adminCrossAppAccessIssuersList**](AdminCrossAppAccessApi.md#adminCrossAppAccessIssuersList) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | List the trusted issuers of Cross App Access |
| [**adminCrossAppAccessIssuersUpdate**](AdminCrossAppAccessApi.md#adminCrossAppAccessIssuersUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Update a trusted issuer of Cross App Access (only the fields that are sent change) |
| [**adminCrossAppAccessPoliciesCreate**](AdminCrossAppAccessApi.md#adminCrossAppAccessPoliciesCreate) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | Create a Cross App Access grant policy |
| [**adminCrossAppAccessPoliciesDelete**](AdminCrossAppAccessApi.md#adminCrossAppAccessPoliciesDelete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Delete a Cross App Access grant policy |
| [**adminCrossAppAccessPoliciesGet**](AdminCrossAppAccessApi.md#adminCrossAppAccessPoliciesGet) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Get a Cross App Access grant policy |
| [**adminCrossAppAccessPoliciesList**](AdminCrossAppAccessApi.md#adminCrossAppAccessPoliciesList) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | List the Cross App Access grant policies |
| [**adminCrossAppAccessPoliciesUpdate**](AdminCrossAppAccessApi.md#adminCrossAppAccessPoliciesUpdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Update a Cross App Access grant policy (only the fields that are sent change) |


<a id="adminCrossAppAccessClientGet"></a>
# **adminCrossAppAccessClientGet**
> AdminCrossAppAccessClientGetResponse adminCrossAppAccessClientGet(orgId, clientId)

Get the Cross App Access flags of an OAuth client

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminCrossAppAccessApi;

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

    AdminCrossAppAccessApi apiInstance = new AdminCrossAppAccessApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String clientId = "clientId_example"; // String | 
    try {
      AdminCrossAppAccessClientGetResponse result = apiInstance.adminCrossAppAccessClientGet(orgId, clientId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminCrossAppAccessApi#adminCrossAppAccessClientGet");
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
| **clientId** | **String**|  | |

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

<a id="adminCrossAppAccessClientUpdate"></a>
# **adminCrossAppAccessClientUpdate**
> AdminCrossAppAccessClientUpdateResponse adminCrossAppAccessClientUpdate(orgId, clientId, crossAppAccessClientWrite)

Set the Cross App Access flags of an OAuth client (only the fields that are sent change)

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminCrossAppAccessApi;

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

    AdminCrossAppAccessApi apiInstance = new AdminCrossAppAccessApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String clientId = "clientId_example"; // String | 
    CrossAppAccessClientWrite crossAppAccessClientWrite = new CrossAppAccessClientWrite(); // CrossAppAccessClientWrite | 
    try {
      AdminCrossAppAccessClientUpdateResponse result = apiInstance.adminCrossAppAccessClientUpdate(orgId, clientId, crossAppAccessClientWrite);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminCrossAppAccessApi#adminCrossAppAccessClientUpdate");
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
| **clientId** | **String**|  | |
| **crossAppAccessClientWrite** | [**CrossAppAccessClientWrite**](CrossAppAccessClientWrite.md)|  | |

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

<a id="adminCrossAppAccessIssuersCreate"></a>
# **adminCrossAppAccessIssuersCreate**
> AdminCrossAppAccessIssuersCreateResponse adminCrossAppAccessIssuersCreate(orgId, crossAppAccessIssuerWrite)

Register a trusted issuer of Cross App Access

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminCrossAppAccessApi;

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

    AdminCrossAppAccessApi apiInstance = new AdminCrossAppAccessApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    CrossAppAccessIssuerWrite crossAppAccessIssuerWrite = new CrossAppAccessIssuerWrite(); // CrossAppAccessIssuerWrite | 
    try {
      AdminCrossAppAccessIssuersCreateResponse result = apiInstance.adminCrossAppAccessIssuersCreate(orgId, crossAppAccessIssuerWrite);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminCrossAppAccessApi#adminCrossAppAccessIssuersCreate");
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
| **crossAppAccessIssuerWrite** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md)|  | |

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

<a id="adminCrossAppAccessIssuersDelete"></a>
# **adminCrossAppAccessIssuersDelete**
> MessageResponse adminCrossAppAccessIssuersDelete(orgId, issuerId)

Remove a trusted issuer of Cross App Access

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminCrossAppAccessApi;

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

    AdminCrossAppAccessApi apiInstance = new AdminCrossAppAccessApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String issuerId = "issuerId_example"; // String | 
    try {
      MessageResponse result = apiInstance.adminCrossAppAccessIssuersDelete(orgId, issuerId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminCrossAppAccessApi#adminCrossAppAccessIssuersDelete");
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
| **issuerId** | **String**|  | |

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

<a id="adminCrossAppAccessIssuersGet"></a>
# **adminCrossAppAccessIssuersGet**
> AdminCrossAppAccessIssuersGetResponse adminCrossAppAccessIssuersGet(orgId, issuerId)

Get a trusted issuer of Cross App Access

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminCrossAppAccessApi;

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

    AdminCrossAppAccessApi apiInstance = new AdminCrossAppAccessApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String issuerId = "issuerId_example"; // String | 
    try {
      AdminCrossAppAccessIssuersGetResponse result = apiInstance.adminCrossAppAccessIssuersGet(orgId, issuerId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminCrossAppAccessApi#adminCrossAppAccessIssuersGet");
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
| **issuerId** | **String**|  | |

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

<a id="adminCrossAppAccessIssuersList"></a>
# **adminCrossAppAccessIssuersList**
> AdminCrossAppAccessIssuersListResponse adminCrossAppAccessIssuersList(orgId)

List the trusted issuers of Cross App Access

The external identity providers whose identity assertions the organization accepts, newest first.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminCrossAppAccessApi;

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

    AdminCrossAppAccessApi apiInstance = new AdminCrossAppAccessApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      AdminCrossAppAccessIssuersListResponse result = apiInstance.adminCrossAppAccessIssuersList(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminCrossAppAccessApi#adminCrossAppAccessIssuersList");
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

<a id="adminCrossAppAccessIssuersUpdate"></a>
# **adminCrossAppAccessIssuersUpdate**
> AdminCrossAppAccessIssuersCreateResponse adminCrossAppAccessIssuersUpdate(orgId, issuerId, crossAppAccessIssuerWrite)

Update a trusted issuer of Cross App Access (only the fields that are sent change)

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminCrossAppAccessApi;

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

    AdminCrossAppAccessApi apiInstance = new AdminCrossAppAccessApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String issuerId = "issuerId_example"; // String | 
    CrossAppAccessIssuerWrite crossAppAccessIssuerWrite = new CrossAppAccessIssuerWrite(); // CrossAppAccessIssuerWrite | 
    try {
      AdminCrossAppAccessIssuersCreateResponse result = apiInstance.adminCrossAppAccessIssuersUpdate(orgId, issuerId, crossAppAccessIssuerWrite);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminCrossAppAccessApi#adminCrossAppAccessIssuersUpdate");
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
| **issuerId** | **String**|  | |
| **crossAppAccessIssuerWrite** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md)|  | |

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

<a id="adminCrossAppAccessPoliciesCreate"></a>
# **adminCrossAppAccessPoliciesCreate**
> AdminCrossAppAccessPoliciesCreateResponse adminCrossAppAccessPoliciesCreate(orgId, crossAppAccessPolicyWrite)

Create a Cross App Access grant policy

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminCrossAppAccessApi;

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

    AdminCrossAppAccessApi apiInstance = new AdminCrossAppAccessApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    CrossAppAccessPolicyWrite crossAppAccessPolicyWrite = new CrossAppAccessPolicyWrite(); // CrossAppAccessPolicyWrite | 
    try {
      AdminCrossAppAccessPoliciesCreateResponse result = apiInstance.adminCrossAppAccessPoliciesCreate(orgId, crossAppAccessPolicyWrite);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminCrossAppAccessApi#adminCrossAppAccessPoliciesCreate");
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
| **crossAppAccessPolicyWrite** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md)|  | |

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

<a id="adminCrossAppAccessPoliciesDelete"></a>
# **adminCrossAppAccessPoliciesDelete**
> MessageResponse adminCrossAppAccessPoliciesDelete(orgId, policyId)

Delete a Cross App Access grant policy

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminCrossAppAccessApi;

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

    AdminCrossAppAccessApi apiInstance = new AdminCrossAppAccessApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String policyId = "policyId_example"; // String | 
    try {
      MessageResponse result = apiInstance.adminCrossAppAccessPoliciesDelete(orgId, policyId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminCrossAppAccessApi#adminCrossAppAccessPoliciesDelete");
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
| **policyId** | **String**|  | |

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

<a id="adminCrossAppAccessPoliciesGet"></a>
# **adminCrossAppAccessPoliciesGet**
> AdminCrossAppAccessPoliciesGetResponse adminCrossAppAccessPoliciesGet(orgId, policyId)

Get a Cross App Access grant policy

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminCrossAppAccessApi;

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

    AdminCrossAppAccessApi apiInstance = new AdminCrossAppAccessApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String policyId = "policyId_example"; // String | 
    try {
      AdminCrossAppAccessPoliciesGetResponse result = apiInstance.adminCrossAppAccessPoliciesGet(orgId, policyId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminCrossAppAccessApi#adminCrossAppAccessPoliciesGet");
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
| **policyId** | **String**|  | |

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

<a id="adminCrossAppAccessPoliciesList"></a>
# **adminCrossAppAccessPoliciesList**
> AdminCrossAppAccessPoliciesListResponse adminCrossAppAccessPoliciesList(orgId)

List the Cross App Access grant policies

Which application may obtain identity assertions for which authorization server, newest first.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminCrossAppAccessApi;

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

    AdminCrossAppAccessApi apiInstance = new AdminCrossAppAccessApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      AdminCrossAppAccessPoliciesListResponse result = apiInstance.adminCrossAppAccessPoliciesList(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminCrossAppAccessApi#adminCrossAppAccessPoliciesList");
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

<a id="adminCrossAppAccessPoliciesUpdate"></a>
# **adminCrossAppAccessPoliciesUpdate**
> AdminCrossAppAccessPoliciesCreateResponse adminCrossAppAccessPoliciesUpdate(orgId, policyId, crossAppAccessPolicyWrite)

Update a Cross App Access grant policy (only the fields that are sent change)

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminCrossAppAccessApi;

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

    AdminCrossAppAccessApi apiInstance = new AdminCrossAppAccessApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String policyId = "policyId_example"; // String | 
    CrossAppAccessPolicyWrite crossAppAccessPolicyWrite = new CrossAppAccessPolicyWrite(); // CrossAppAccessPolicyWrite | 
    try {
      AdminCrossAppAccessPoliciesCreateResponse result = apiInstance.adminCrossAppAccessPoliciesUpdate(orgId, policyId, crossAppAccessPolicyWrite);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminCrossAppAccessApi#adminCrossAppAccessPoliciesUpdate");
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
| **policyId** | **String**|  | |
| **crossAppAccessPolicyWrite** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md)|  | |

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

