# AdminExternalUserIssuersApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**checkExternalUserToken**](AdminExternalUserIssuersApi.md#checkExternalUserToken) | **POST** /orgs/{orgId}/api/v1/admin/external-user-issuers/check | Check a token of an identity provider |
| [**createExternalUserIssuer**](AdminExternalUserIssuersApi.md#createExternalUserIssuer) | **POST** /orgs/{orgId}/api/v1/admin/external-user-issuers | Register an identity provider for users |
| [**deleteExternalUserIssuer**](AdminExternalUserIssuersApi.md#deleteExternalUserIssuer) | **DELETE** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Remove a registered identity provider for users |
| [**getExternalUserIssuer**](AdminExternalUserIssuersApi.md#getExternalUserIssuer) | **GET** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Get a registered identity provider for users |
| [**listExternalUserIssuers**](AdminExternalUserIssuersApi.md#listExternalUserIssuers) | **GET** /orgs/{orgId}/api/v1/admin/external-user-issuers | List the registered identity providers for users |
| [**updateExternalUserIssuer**](AdminExternalUserIssuersApi.md#updateExternalUserIssuer) | **PATCH** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Change a registered identity provider for users |


<a id="checkExternalUserToken"></a>
# **checkExternalUserToken**
> AdminAgentsGetResponse checkExternalUserToken(orgId, checkExternalUserTokenRequest)

Check a token of an identity provider

Runs the checks that the token endpoint makes on a token of a registered identity provider and reports each one. Nothing is stored or changed, no account is created, and the token is not logged. Use a token of a test user. At most 20 checks per minute for one caller.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminExternalUserIssuersApi;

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

    AdminExternalUserIssuersApi apiInstance = new AdminExternalUserIssuersApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    CheckExternalUserTokenRequest checkExternalUserTokenRequest = new CheckExternalUserTokenRequest(); // CheckExternalUserTokenRequest | 
    try {
      AdminAgentsGetResponse result = apiInstance.checkExternalUserToken(orgId, checkExternalUserTokenRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminExternalUserIssuersApi#checkExternalUserToken");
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
| **checkExternalUserTokenRequest** | [**CheckExternalUserTokenRequest**](CheckExternalUserTokenRequest.md)|  | |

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

<a id="createExternalUserIssuer"></a>
# **createExternalUserIssuer**
> CreateExternalUserIssuerResponse createExternalUserIssuer(orgId, createExternalUserIssuerRequest)

Register an identity provider for users

Registers an outside issuer whose tokens prove which user an agent acts for. From then on an agent on the list can exchange a token of that issuer at the token endpoint. The plan sets how many registrations an organization may have. A call with a user token needs a sign-in in the last 10 minutes.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminExternalUserIssuersApi;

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

    AdminExternalUserIssuersApi apiInstance = new AdminExternalUserIssuersApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    CreateExternalUserIssuerRequest createExternalUserIssuerRequest = new CreateExternalUserIssuerRequest(); // CreateExternalUserIssuerRequest | 
    try {
      CreateExternalUserIssuerResponse result = apiInstance.createExternalUserIssuer(orgId, createExternalUserIssuerRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminExternalUserIssuersApi#createExternalUserIssuer");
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
| **createExternalUserIssuerRequest** | [**CreateExternalUserIssuerRequest**](CreateExternalUserIssuerRequest.md)|  | |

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

<a id="deleteExternalUserIssuer"></a>
# **deleteExternalUserIssuer**
> DeleteExternalUserIssuerResponse deleteExternalUserIssuer(orgId, id)

Remove a registered identity provider for users

The token endpoint refuses the tokens of this issuer from now on, and the tokens that agents hold for its users are ended. The accounts stay in the users list: no agent can get a token for them, and they cannot sign in. A later registration of the same issuer creates new accounts. A call with a user token needs a sign-in in the last 10 minutes.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminExternalUserIssuersApi;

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

    AdminExternalUserIssuersApi apiInstance = new AdminExternalUserIssuersApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String id = "id_example"; // String | 
    try {
      DeleteExternalUserIssuerResponse result = apiInstance.deleteExternalUserIssuer(orgId, id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminExternalUserIssuersApi#deleteExternalUserIssuer");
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

<a id="getExternalUserIssuer"></a>
# **getExternalUserIssuer**
> CreateExternalUserIssuerResponse getExternalUserIssuer(orgId, id)

Get a registered identity provider for users

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminExternalUserIssuersApi;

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

    AdminExternalUserIssuersApi apiInstance = new AdminExternalUserIssuersApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String id = "id_example"; // String | 
    try {
      CreateExternalUserIssuerResponse result = apiInstance.getExternalUserIssuer(orgId, id);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminExternalUserIssuersApi#getExternalUserIssuer");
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

<a id="listExternalUserIssuers"></a>
# **listExternalUserIssuers**
> ListExternalUserIssuersResponse listExternalUserIssuers(orgId)

List the registered identity providers for users

Every registration of the organization, newest first, each with the number of accounts that it has created.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminExternalUserIssuersApi;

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

    AdminExternalUserIssuersApi apiInstance = new AdminExternalUserIssuersApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      ListExternalUserIssuersResponse result = apiInstance.listExternalUserIssuers(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminExternalUserIssuersApi#listExternalUserIssuers");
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

<a id="updateExternalUserIssuer"></a>
# **updateExternalUserIssuer**
> UpdateExternalUserIssuerResponse updateExternalUserIssuer(orgId, id, updateExternalUserIssuerRequest)

Change a registered identity provider for users

Changes the fields that you send; the others keep their value. The issuer cannot be changed. A change of the keys, audiences, authorized parties, required claims or scopes, and switching the registration off, end the tokens that agents hold for its users. Removing an agent ends the tokens of that agent. Switching a registration on needs the plan feature; every other change does not. A call with a user token needs a sign-in in the last 10 minutes.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.auth.*;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.AdminExternalUserIssuersApi;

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

    AdminExternalUserIssuersApi apiInstance = new AdminExternalUserIssuersApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    String id = "id_example"; // String | 
    UpdateExternalUserIssuerRequest updateExternalUserIssuerRequest = new UpdateExternalUserIssuerRequest(); // UpdateExternalUserIssuerRequest | 
    try {
      UpdateExternalUserIssuerResponse result = apiInstance.updateExternalUserIssuer(orgId, id, updateExternalUserIssuerRequest);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling AdminExternalUserIssuersApi#updateExternalUserIssuer");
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
| **updateExternalUserIssuerRequest** | [**UpdateExternalUserIssuerRequest**](UpdateExternalUserIssuerRequest.md)|  | |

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

