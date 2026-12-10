# # AuthorizationServerMetadata

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**issuer** | **string** |  |
**authorizationEndpoint** | **string** |  |
**tokenEndpoint** | **string** |  |
**responseTypesSupported** | **string[]** |  |
**jwksUri** | **string** |  |
**registrationEndpoint** | **string** |  | [optional]
**scopesSupported** | **string[]** | Standard OIDC scopes plus the organization&#39;s MCP scope vocabulary. | [optional]
**responseModesSupported** | **string[]** |  | [optional]
**authorizationSigningAlgValuesSupported** | **string[]** | JARM signing algorithms. | [optional]
**grantTypesSupported** | **string[]** |  | [optional]
**tokenEndpointAuthMethodsSupported** | **string[]** |  | [optional]
**tokenEndpointAuthSigningAlgValuesSupported** | **string[]** |  | [optional]
**serviceDocumentation** | **string** |  | [optional]
**uiLocalesSupported** | **string[]** |  | [optional]
**revocationEndpoint** | **string** |  | [optional]
**revocationEndpointAuthMethodsSupported** | **string[]** |  | [optional]
**introspectionEndpoint** | **string** |  | [optional]
**introspectionEndpointAuthMethodsSupported** | **string[]** |  | [optional]
**codeChallengeMethodsSupported** | **string[]** |  | [optional]
**authorizationResponseIssParameterSupported** | **bool** |  | [optional]
**requestParameterSupported** | **bool** |  | [optional]
**requestUriParameterSupported** | **bool** |  | [optional]
**requireRequestUriRegistration** | **bool** |  | [optional]
**requireSignedRequestObject** | **bool** |  | [optional]
**requestObjectSigningAlgValuesSupported** | **string[]** |  | [optional]
**deviceAuthorizationEndpoint** | **string** |  | [optional]
**pushedAuthorizationRequestEndpoint** | **string** |  | [optional]
**requirePushedAuthorizationRequests** | **bool** |  | [optional]
**dpopSigningAlgValuesSupported** | **string[]** |  | [optional]
**backchannelAuthenticationEndpoint** | **string** |  | [optional]
**backchannelTokenDeliveryModesSupported** | **string[]** |  | [optional]
**backchannelUserCodeParameterSupported** | **bool** |  | [optional]
**resourceIndicatorsSupported** | **bool** |  | [optional]
**entityProfilesSupported** | **string[]** |  | [optional]
**clientIdMetadataDocumentSupported** | **bool** | Present (true) unless the organization switched Client ID Metadata Documents off. | [optional]
**protectedResources** | **string[]** | Personal Agent Protocol: https://{domain} for each of the organization&#39;s Company domains, then the other resources that it offers personal agents. Only while the protocol is switched on, and only in the document of the issuer that the organization chose as its Company identifier. | [optional]
**authorizationGrantProfilesSupported** | **string[]** | Only when the organization accepts ID-JAGs (urn:ietf:params:oauth:grant-profile:id-jag) or Workload Authorization Grants (urn:ietf:params:oauth:grant-profile:wag). | [optional]
**authorizationDetailsTypesSupported** | **string[]** | RFC 9396 §10: the organization&#39;s authorization details types, which its applications may request with authorization_details in a user sign-in. Only when the organization defined at least one. | [optional]
**opPolicyUri** | **string** | The Privacy policy URL of the organization&#39;s login page settings. Only when it is set. | [optional]
**opTosUri** | **string** | The Terms of service URL of the organization&#39;s login page settings. Only when it is set. | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
